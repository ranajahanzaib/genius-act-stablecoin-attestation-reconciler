use std::{
    collections::{BTreeMap, HashMap},
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use chrono::Utc;
use reqwest::{Client, StatusCode, header};
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::sync::Mutex;
use zip::ZipArchive;

use reserveledger_domain::Money;

pub const SEC_DATASETS_PAGE: &str =
    "https://www.sec.gov/data-research/sec-markets-data/dera-form-n-mfp-data-sets";
pub const SEC_SERIES_ID: &str = "S000077205";
pub const SEC_REGISTRANT_CIK: &str = "0000844779";
const MAX_HTTP_BYTES: usize = 40 * 1024 * 1024;
const MAX_ARCHIVE_ENTRIES: usize = 128;
const MAX_EXPANDED_BYTES: u64 = 128 * 1024 * 1024;
const MAX_TABLE_BYTES: u64 = 96 * 1024 * 1024;
const REQUEST_INTERVAL: Duration = Duration::from_secs(1);
const USER_AGENT_EXAMPLE: &str = "ReserveLedger contact@example.org";

#[derive(Debug)]
pub enum EdgarError {
    InvalidUserAgent,
    InvalidSourceUrl,
    Http(String),
    HttpStatus(u16),
    TooLarge,
    MissingDataset(String),
    InvalidArchive(String),
    InvalidTable(String),
    InvalidAmount { field: String, value: String },
    NoTargetFilings,
    Io(std::io::Error),
    Serialize(serde_json::Error),
}

impl std::fmt::Display for EdgarError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidUserAgent => write!(
                f,
                "SEC_USER_AGENT must identify the application and include a real contact email (for example, {USER_AGENT_EXAMPLE}); configure your own address"
            ),
            Self::InvalidSourceUrl => write!(
                f,
                "source URL is outside the official SEC N-MFP dataset allowlist"
            ),
            Self::Http(message) => write!(f, "SEC request failed: {message}"),
            Self::HttpStatus(status) => write!(f, "SEC returned HTTP {status}"),
            Self::TooLarge => write!(
                f,
                "SEC response or expanded archive exceeded the configured safety limit"
            ),
            Self::MissingDataset(name) => write!(f, "SEC archive is missing required table {name}"),
            Self::InvalidArchive(message) => {
                write!(f, "SEC ZIP archive could not be read safely: {message}")
            }
            Self::InvalidTable(message) => {
                write!(f, "SEC tabular file is not supported: {message}")
            }
            Self::InvalidAmount { field, value } => write!(
                f,
                "SEC amount field {field} is not an exact supported decimal: {value}"
            ),
            Self::NoTargetFilings => write!(
                f,
                "the selected SEC dataset contains no Circle Reserve Fund filing for series {SEC_SERIES_ID}"
            ),
            Self::Io(error) => write!(f, "artifact storage failed: {error}"),
            Self::Serialize(error) => write!(f, "artifact serialization failed: {error}"),
        }
    }
}

impl std::error::Error for EdgarError {}
impl From<std::io::Error> for EdgarError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}
impl From<serde_json::Error> for EdgarError {
    fn from(value: serde_json::Error) -> Self {
        Self::Serialize(value)
    }
}

#[derive(Clone)]
pub struct SecClient {
    client: Client,
    last_request: Arc<Mutex<Option<Instant>>>,
}

#[derive(Clone, Debug, Default)]
pub struct ConditionalRequest {
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

#[derive(Clone, Debug)]
pub enum FetchOutcome {
    NotModified {
        etag: Option<String>,
        last_modified: Option<String>,
    },
    Downloaded {
        url: String,
        content_type: Option<String>,
        etag: Option<String>,
        last_modified: Option<String>,
        bytes: Vec<u8>,
    },
}

impl SecClient {
    pub fn new(user_agent: &str) -> Result<Self, EdgarError> {
        let value = user_agent.trim();
        if value.len() < 8
            || value.len() > 255
            || !value.contains('@')
            || value.contains('\n')
            || value.contains('\r')
        {
            return Err(EdgarError::InvalidUserAgent);
        }
        let client = Client::builder()
            .user_agent(value)
            .timeout(Duration::from_secs(60))
            .redirect(reqwest::redirect::Policy::limited(3))
            .build()
            .map_err(|error| EdgarError::Http(error.to_string()))?;
        Ok(Self {
            client,
            last_request: Arc::new(Mutex::new(None)),
        })
    }

    async fn pace(&self) {
        let mut previous = self.last_request.lock().await;
        if let Some(last) = *previous {
            let elapsed = last.elapsed();
            if elapsed < REQUEST_INTERVAL {
                tokio::time::sleep(REQUEST_INTERVAL - elapsed).await;
            }
        }
        *previous = Some(Instant::now());
    }

    async fn get_bytes(
        &self,
        url: &str,
        conditional: &ConditionalRequest,
    ) -> Result<(StatusCode, reqwest::Response), EdgarError> {
        if !allowed_sec_url(url) {
            return Err(EdgarError::InvalidSourceUrl);
        }
        self.pace().await;
        let mut request = self.client.get(url).header(
            header::ACCEPT,
            "application/zip, text/html;q=0.9, */*;q=0.1",
        );
        if let Some(value) = &conditional.etag {
            request = request.header(header::IF_NONE_MATCH, value);
        }
        if let Some(value) = &conditional.last_modified {
            request = request.header(header::IF_MODIFIED_SINCE, value);
        }
        let response = request
            .send()
            .await
            .map_err(|error| EdgarError::Http(error.to_string()))?;
        if response.url().host_str() != Some("www.sec.gov") || response.url().scheme() != "https" {
            return Err(EdgarError::InvalidSourceUrl);
        }
        let status = response.status();
        Ok((status, response))
    }

    pub async fn discover_latest_dataset(
        &self,
        conditional: &ConditionalRequest,
    ) -> Result<FetchOutcome, EdgarError> {
        let (status, response) = self.get_bytes(SEC_DATASETS_PAGE, conditional).await?;
        if status == StatusCode::NOT_MODIFIED {
            return Ok(FetchOutcome::NotModified {
                etag: header_text(response.headers(), header::ETAG),
                last_modified: header_text(response.headers(), header::LAST_MODIFIED),
            });
        }
        if !status.is_success() {
            return Err(EdgarError::HttpStatus(status.as_u16()));
        }
        let html = read_limited(response, MAX_HTTP_BYTES).await?;
        let document = Html::parse_document(
            std::str::from_utf8(&html).map_err(|e| EdgarError::Http(e.to_string()))?,
        );
        let selector =
            Selector::parse("a[href]").map_err(|e| EdgarError::InvalidTable(e.to_string()))?;
        let base =
            reqwest::Url::parse(SEC_DATASETS_PAGE).map_err(|e| EdgarError::Http(e.to_string()))?;
        let mut dataset_url = None;
        for anchor in document.select(&selector) {
            let Some(href) = anchor.value().attr("href") else {
                continue;
            };
            let candidate = base
                .join(href)
                .map_err(|e| EdgarError::Http(e.to_string()))?;
            if allowed_dataset_url(candidate.as_str()) {
                dataset_url = Some(candidate.to_string());
                break;
            }
        }
        let dataset_url = dataset_url.ok_or_else(|| {
            EdgarError::MissingDataset(
                "latest monthly ZIP link on the official SEC data page".into(),
            )
        })?;
        let prior = ConditionalRequest {
            etag: None,
            last_modified: None,
        };
        self.fetch_dataset(&dataset_url, &prior).await
    }

    pub async fn fetch_dataset(
        &self,
        url: &str,
        conditional: &ConditionalRequest,
    ) -> Result<FetchOutcome, EdgarError> {
        if !allowed_dataset_url(url) {
            return Err(EdgarError::InvalidSourceUrl);
        }
        let (status, response) = self.get_bytes(url, conditional).await?;
        let etag = header_text(response.headers(), header::ETAG);
        let last_modified = header_text(response.headers(), header::LAST_MODIFIED);
        if status == StatusCode::NOT_MODIFIED {
            return Ok(FetchOutcome::NotModified {
                etag,
                last_modified,
            });
        }
        if !status.is_success() {
            return Err(EdgarError::HttpStatus(status.as_u16()));
        }
        let content_type = header_text(response.headers(), header::CONTENT_TYPE);
        let bytes = read_limited(response, MAX_HTTP_BYTES).await?;
        if !bytes.starts_with(b"PK\x03\x04") {
            return Err(EdgarError::InvalidArchive(
                "response did not have ZIP signature".into(),
            ));
        }
        Ok(FetchOutcome::Downloaded {
            url: url.to_string(),
            content_type,
            etag,
            last_modified,
            bytes,
        })
    }
}

async fn read_limited(
    mut response: reqwest::Response,
    limit: usize,
) -> Result<Vec<u8>, EdgarError> {
    if response
        .content_length()
        .is_some_and(|length| length > limit as u64)
    {
        return Err(EdgarError::TooLarge);
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| EdgarError::Http(error.to_string()))?
    {
        if bytes.len().saturating_add(chunk.len()) > limit {
            return Err(EdgarError::TooLarge);
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

fn header_text(headers: &header::HeaderMap, name: header::HeaderName) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

fn allowed_sec_url(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|url| {
        url.scheme() == "https"
            && url.host_str() == Some("www.sec.gov")
            && url.username().is_empty()
            && url.password().is_none()
    })
}

fn allowed_dataset_url(url: &str) -> bool {
    if !allowed_sec_url(url) {
        return false;
    }
    let Ok(parsed) = reqwest::Url::parse(url) else {
        return false;
    };
    parsed
        .path()
        .starts_with("/files/dera/data/form-n-mfp-data-sets/")
        && parsed.path().ends_with("_nmfp.zip")
        && parsed.query().is_none()
        && parsed.fragment().is_none()
        && parsed
            .path()
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'_' | b'-'))
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReportedAmount {
    pub source_text: String,
    pub normalized: Money,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Collateral {
    pub source_row_number: u32,
    pub issuer: Option<String>,
    pub maturity_date: Option<String>,
    pub cusip: Option<String>,
    pub principal: Option<ReportedAmount>,
    pub market_value: Option<ReportedAmount>,
    pub investment_category: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Holding {
    pub source_row_number: u32,
    pub accession_number: String,
    pub security_id: String,
    pub issuer: Option<String>,
    pub title: Option<String>,
    pub cusip: Option<String>,
    pub isin: Option<String>,
    pub investment_category: Option<String>,
    pub acquisition_date: Option<String>,
    pub wam_maturity_date: Option<String>,
    pub wal_maturity_date: Option<String>,
    pub legal_maturity_date: Option<String>,
    pub value_with_sponsor_support: Option<ReportedAmount>,
    pub value_without_sponsor_support: Option<ReportedAmount>,
    pub percentage_of_fund_net_assets: Option<String>,
    pub repurchase_agreement: bool,
    pub daily_liquid_asset: Option<bool>,
    pub weekly_liquid_asset: Option<bool>,
    pub illiquid: Option<bool>,
    pub collateral: Vec<Collateral>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FundFiling {
    pub accession_number: String,
    pub form: String,
    pub filing_date: String,
    pub report_date: String,
    pub registrant_cik: String,
    pub registrant_name: Option<String>,
    pub series_id: String,
    pub series_name: Option<String>,
    pub holdings: Vec<Holding>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SecArtifactManifest {
    pub source_id: String,
    pub original_url: String,
    pub sha256: String,
    pub mime_type: Option<String>,
    pub downloaded_at_unix: u64,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub parser_version: String,
    pub reporting_periods: Vec<String>,
}

pub fn parse_nmfp_archive(bytes: &[u8]) -> Result<Vec<FundFiling>, EdgarError> {
    if bytes.len() > MAX_HTTP_BYTES {
        return Err(EdgarError::TooLarge);
    }
    let cursor = Cursor::new(bytes);
    let mut archive =
        ZipArchive::new(cursor).map_err(|e| EdgarError::InvalidArchive(e.to_string()))?;
    if archive.len() > MAX_ARCHIVE_ENTRIES {
        return Err(EdgarError::TooLarge);
    }
    let mut expanded = 0_u64;
    let mut tables: HashMap<String, Vec<u8>> = HashMap::new();
    for index in 0..archive.len() {
        let file = archive
            .by_index(index)
            .map_err(|e| EdgarError::InvalidArchive(e.to_string()))?;
        let entry_name = file
            .name()
            .map_err(|e| EdgarError::InvalidArchive(e.to_string()))?;
        let name = entry_name
            .rsplit('/')
            .next()
            .unwrap_or(entry_name.as_ref())
            .to_ascii_uppercase();
        let Some(logical_name) = logical_table_name(&name) else {
            continue;
        };
        let declared_size = file.size();
        expanded = expanded.saturating_add(declared_size);
        if declared_size > MAX_TABLE_BYTES || expanded > MAX_EXPANDED_BYTES {
            return Err(EdgarError::TooLarge);
        }
        let mut body = Vec::with_capacity(declared_size as usize);
        file.take(MAX_TABLE_BYTES + 1).read_to_end(&mut body)?;
        if body.len() as u64 > MAX_TABLE_BYTES || body.len() as u64 != declared_size {
            return Err(EdgarError::TooLarge);
        }
        if tables.insert(logical_name.to_owned(), body).is_some() {
            return Err(EdgarError::InvalidArchive(format!(
                "duplicate {logical_name} table"
            )));
        }
    }
    let submissions = table(&tables, "SUBMISSION.TSV")?;
    let holdings_table = table(&tables, "SCHPORTFOLIOSECURITIES.TSV")?;
    let collateral_table = tables.get("COLLATERALISSUERS.TSV").map(Vec::as_slice);
    parse_tables(submissions, holdings_table, collateral_table)
}

fn logical_table_name(name: &str) -> Option<&'static str> {
    if name.contains("SCHPORTFOLIOSECURITIES") {
        Some("SCHPORTFOLIOSECURITIES.TSV")
    } else if name.contains("COLLATERALISSUERS") {
        Some("COLLATERALISSUERS.TSV")
    } else if name.contains("SUBMISSION") {
        Some("SUBMISSION.TSV")
    } else {
        None
    }
}

fn table<'a>(tables: &'a HashMap<String, Vec<u8>>, name: &str) -> Result<&'a [u8], EdgarError> {
    tables
        .get(name)
        .map(Vec::as_slice)
        .ok_or_else(|| EdgarError::MissingDataset(name.into()))
}

type Row = BTreeMap<String, String>;
fn read_rows(bytes: &[u8], name: &str) -> Result<Vec<Row>, EdgarError> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b'\t')
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(bytes);
    let headers = reader
        .headers()
        .map_err(|e| EdgarError::InvalidTable(format!("{name}: {e}")))?
        .iter()
        .map(|s| s.trim().to_ascii_uppercase())
        .collect::<Vec<_>>();
    let mut rows = Vec::new();
    for (record_index, record) in reader.records().enumerate() {
        let record = record.map_err(|e| EdgarError::InvalidTable(format!("{name}: {e}")))?;
        let mut row = BTreeMap::new();
        for (index, value) in record.iter().enumerate() {
            if let Some(header) = headers.get(index) {
                row.insert(header.clone(), value.trim().to_string());
            }
        }
        row.insert("_SOURCE_ROW".into(), (record_index + 2).to_string());
        rows.push(row);
    }
    Ok(rows)
}

fn field<'a>(row: &'a Row, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .find_map(|key| row.get(*key))
        .map(String::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty() && !value.eq_ignore_ascii_case("NULL"))
}
fn required<'a>(row: &'a Row, key: &str) -> Result<&'a str, EdgarError> {
    field(row, &[key])
        .ok_or_else(|| EdgarError::InvalidTable(format!("missing required column value {key}")))
}
fn optional_text(row: &Row, keys: &[&str]) -> Option<String> {
    field(row, keys).map(str::to_owned)
}
fn parse_amount(
    row: &Row,
    keys: &[&str],
    display: &str,
) -> Result<Option<ReportedAmount>, EdgarError> {
    let Some(value) = field(row, keys) else {
        return Ok(None);
    };
    Money::parse_decimal(value)
        .map(|normalized| {
            Some(ReportedAmount {
                source_text: value.to_owned(),
                normalized,
            })
        })
        .map_err(|_| EdgarError::InvalidAmount {
            field: display.into(),
            value: value.into(),
        })
}
fn parse_flag(value: Option<&str>) -> Option<bool> {
    match value?.trim().to_ascii_uppercase().as_str() {
        "Y" | "YES" | "TRUE" => Some(true),
        "N" | "NO" | "FALSE" => Some(false),
        _ => None,
    }
}

fn parse_tables(
    submission_bytes: &[u8],
    holdings_bytes: &[u8],
    collateral_bytes: Option<&[u8]>,
) -> Result<Vec<FundFiling>, EdgarError> {
    let submission_rows = read_rows(submission_bytes, "SUBMISSION.TSV")?;
    let holdings_rows = read_rows(holdings_bytes, "SCHPORTFOLIOSECURITIES.TSV")?;
    let collateral_rows = collateral_bytes
        .map(|bytes| read_rows(bytes, "COLLATERALISSUERS.TSV"))
        .transpose()?
        .unwrap_or_default();
    let mut filings = HashMap::<String, FundFiling>::new();
    for row in submission_rows {
        if field(&row, &["SERIESID"]) != Some(SEC_SERIES_ID)
            || field(&row, &["FILER_CIK", "FILERCIK"]) != Some(SEC_REGISTRANT_CIK)
        {
            continue;
        }
        let accession = required(&row, "ACCESSION_NUMBER")?.to_owned();
        let filing = FundFiling {
            accession_number: accession.clone(),
            form: required(&row, "SUBMISSIONTYPE")?.to_owned(),
            filing_date: required(&row, "FILING_DATE")?.to_owned(),
            report_date: required(&row, "REPORTDATE")?.to_owned(),
            registrant_cik: SEC_REGISTRANT_CIK.to_owned(),
            registrant_name: optional_text(&row, &["REGISTRANTFULLNAME", "REGISTRANT"]),
            series_id: SEC_SERIES_ID.to_owned(),
            series_name: optional_text(&row, &["NAMEOFSERIES", "SERIES_NAME"]),
            holdings: Vec::new(),
        };
        if filings.insert(accession, filing).is_some() {
            return Err(EdgarError::InvalidTable(
                "duplicate SEC accession in SUBMISSION table".into(),
            ));
        }
    }
    if filings.is_empty() {
        return Err(EdgarError::NoTargetFilings);
    }

    let mut collateral_by_key = HashMap::<(String, String), Vec<Collateral>>::new();
    for row in collateral_rows {
        let (Some(accession), Some(security_id)) = (
            field(&row, &["ACCESSION_NUMBER"]),
            field(&row, &["SECURITY_ID"]),
        ) else {
            continue;
        };
        collateral_by_key
            .entry((accession.into(), security_id.into()))
            .or_default()
            .push(Collateral {
                source_row_number: required(&row, "_SOURCE_ROW")?.parse().map_err(|_| {
                    EdgarError::InvalidTable("invalid collateral source row".into())
                })?,
                issuer: optional_text(&row, &["NAMEOFCOLLATERALISSUER"]),
                maturity_date: optional_text(&row, &["COLLATERALMATURITYDATE"]),
                cusip: optional_text(&row, &["CUSIPMEMBER"]),
                principal: parse_amount(
                    &row,
                    &["PRINCIPALAMOUNTTOTHENEARESTC"],
                    "PRINCIPALAMOUNTTOTHENEARESTC",
                )?,
                market_value: parse_amount(
                    &row,
                    &["VALUEOFCOLLATERALTOTHENEARESTC"],
                    "VALUEOFCOLLATERALTOTHENEARESTC",
                )?,
                investment_category: optional_text(&row, &["CTGRYINVESTMENTSRPRSNTSCOLLATE"]),
            });
    }
    for row in holdings_rows {
        let (Some(accession), Some(security_id)) = (
            field(&row, &["ACCESSION_NUMBER"]),
            field(&row, &["SECURITY_ID"]),
        ) else {
            continue;
        };
        let Some(filing) = filings.get_mut(accession) else {
            continue;
        };
        let category = optional_text(&row, &["INVESTMENTCATEGORY"]);
        let is_repo = category
            .as_deref()
            .is_some_and(|value| value.to_ascii_lowercase().contains("repurchase"));
        let collateral = collateral_by_key
            .remove(&(accession.to_owned(), security_id.to_owned()))
            .unwrap_or_default();
        filing.holdings.push(Holding {
            source_row_number: required(&row, "_SOURCE_ROW")?
                .parse()
                .map_err(|_| EdgarError::InvalidTable("invalid holdings source row".into()))?,
            accession_number: accession.into(),
            security_id: security_id.into(),
            issuer: optional_text(&row, &["NAMEOFISSUER"]),
            title: optional_text(&row, &["TITLEOFISSUER"]),
            cusip: optional_text(&row, &["CUSIP_NUMBER"]),
            isin: optional_text(&row, &["ISIN"]),
            investment_category: category,
            acquisition_date: optional_text(
                &row,
                &["INVESTMENTACQUISITIONDATE", "ACQUISITIONDATE"],
            ),
            wam_maturity_date: optional_text(&row, &["INVESTMENTMATURITYDATEWAM"]),
            wal_maturity_date: optional_text(&row, &["INVESTMENTMATURITYDATEWAL"]),
            legal_maturity_date: optional_text(&row, &["FINALLEGALINVESTMENTMATURITYDA"]),
            value_with_sponsor_support: parse_amount(
                &row,
                &["INCLUDINGVALUEOFANYSPONSORSUPP"],
                "INCLUDINGVALUEOFANYSPONSORSUPP",
            )?,
            value_without_sponsor_support: parse_amount(
                &row,
                &[
                    "EXCLUDINGVALUEOFANYSPONSORSUPP",
                    "EXCLUDINGVALUEOFANYSUPPORT",
                ],
                "EXCLUDINGVALUEOFANYSUPPORT",
            )?,
            percentage_of_fund_net_assets: optional_text(&row, &["PERCENTAGEOFMONEYMARKETFUNDNET"]),
            repurchase_agreement: is_repo,
            daily_liquid_asset: parse_flag(field(&row, &["DAILYLIQUIDASSETSECURITYFLAG"])),
            weekly_liquid_asset: parse_flag(field(&row, &["WEEKLYLIQUIDASSETSECURITYFLAG"])),
            illiquid: parse_flag(field(&row, &["ILLIQUIDSECURITYFLAG"])),
            collateral,
        });
    }
    let mut result = filings.into_values().collect::<Vec<_>>();
    result.sort_by(|left, right| {
        (
            left.report_date.as_str(),
            left.filing_date.as_str(),
            left.accession_number.as_str(),
        )
            .cmp(&(
                right.report_date.as_str(),
                right.filing_date.as_str(),
                right.accession_number.as_str(),
            ))
    });
    Ok(result)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoredSnapshot {
    pub archive_path: PathBuf,
    pub parsed_path: PathBuf,
    pub manifest_path: PathBuf,
    pub manifest: SecArtifactManifest,
    pub filing_count: usize,
    pub holding_count: usize,
}

pub fn store_snapshot(
    output_directory: &Path,
    url: &str,
    content_type: Option<String>,
    etag: Option<String>,
    last_modified: Option<String>,
    bytes: &[u8],
) -> Result<StoredSnapshot, EdgarError> {
    if !allowed_dataset_url(url) {
        return Err(EdgarError::InvalidSourceUrl);
    }
    let filings = parse_nmfp_archive(bytes)?;
    let mut digest = Sha256::new();
    digest.update(bytes);
    let sha256 = digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let artifact_dir = output_directory.join("sec-nmfp");
    std::fs::create_dir_all(&artifact_dir)?;
    let archive_path = artifact_dir.join(format!("{sha256}.zip"));
    write_once(&archive_path, bytes)?;
    let parsed_path = artifact_dir.join(format!("{sha256}-parser-1.json"));
    let parsed_bytes = serde_json::to_vec_pretty(&filings)?;
    write_once(&parsed_path, &parsed_bytes)?;
    let manifest_path = artifact_dir.join(format!("{sha256}.manifest.json"));
    let mut reporting_periods = filings
        .iter()
        .map(|filing| filing.report_date.clone())
        .collect::<Vec<_>>();
    reporting_periods.sort();
    reporting_periods.dedup();
    let generated_manifest = SecArtifactManifest {
        source_id: "sec-nmfp-monthly".into(),
        original_url: url.into(),
        sha256,
        mime_type: content_type,
        downloaded_at_unix: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        etag,
        last_modified,
        parser_version: "sec-nmfp-tabular/1".into(),
        reporting_periods,
    };
    let manifest = if manifest_path.exists() {
        let prior: SecArtifactManifest = serde_json::from_slice(&std::fs::read(&manifest_path)?)?;
        if prior.sha256 != generated_manifest.sha256
            || prior.original_url != generated_manifest.original_url
        {
            return Err(EdgarError::Io(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "existing manifest does not match downloaded artifact",
            )));
        }
        prior
    } else {
        let manifest_bytes = serde_json::to_vec_pretty(&generated_manifest)?;
        write_once(&manifest_path, &manifest_bytes)?;
        generated_manifest
    };
    Ok(StoredSnapshot {
        archive_path,
        parsed_path,
        manifest_path,
        manifest,
        filing_count: filings.len(),
        holding_count: filings.iter().map(|filing| filing.holdings.len()).sum(),
    })
}

fn write_once(path: &Path, bytes: &[u8]) -> Result<(), EdgarError> {
    if path.exists() {
        let current = std::fs::read(path)?;
        if current == bytes {
            return Ok(());
        }
        return Err(EdgarError::Io(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            format!(
                "refusing to overwrite immutable artifact {}",
                path.display()
            ),
        )));
    }
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    match std::fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = std::fs::remove_file(&tmp);
            Err(EdgarError::Io(error))
        }
    }
}

pub fn current_timestamp_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

#[cfg(test)]
mod tests {
    use super::*;
    use zip::{ZipWriter, write::SimpleFileOptions};

    // Synthetic parser fixture only. It is not sourced from an SEC filing and is never included in product data.
    fn synthetic_archive() -> Vec<u8> {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default();
        writer.start_file("SUBMISSION.tsv", options).unwrap();
        writer.write_all(b"ACCESSION_NUMBER\tFILING_DATE\tSUBMISSIONTYPE\tREPORTDATE\tFILER_CIK\tREGISTRANTFULLNAME\tSERIESID\tNAMEOFSERIES\n0000000001-26-000001\t2026-11-05\tN-MFP3\t2026-10-31\t0000844779\tSynthetic Filer\tS000077205\tCircle Reserve Fund\n0000000002-26-000002\t2026-11-05\tN-MFP3\t2026-10-31\t0000844779\tOther Filer\tS000000000\tOther fund\n").unwrap();
        writer
            .start_file("SCHPORTFOLIOSECURITIES.tsv", options)
            .unwrap();
        writer.write_all(b"ACCESSION_NUMBER\tSECURITY_ID\tNAMEOFISSUER\tTITLEOFISSUER\tCUSIP_NUMBER\tISIN\tINVESTMENTCATEGORY\tINCLUDINGVALUEOFANYSPONSORSUPP\tEXCLUDINGVALUEOFANYSUPPORT\tFINALLEGALINVESTMENTMATURITYDA\tPERCENTAGEOFMONEYMARKETFUNDNET\tDAILYLIQUIDASSETSECURITYFLAG\n0000000001-26-000001\t1\tSynthetic Treasury\tSynthetic Bill\t000000000\tUS0000000000\tU.S. Treasury\t1000.25\t1000.25\t2026-12-15\t1.25\tY\n0000000002-26-000002\t1\tUnrelated\tUnrelated\t\t\tOther\t99.00\t99.00\t\t\tN\n").unwrap();
        writer.start_file("COLLATERALISSUERS.tsv", options).unwrap();
        writer.write_all(b"ACCESSION_NUMBER\tSECURITY_ID\tNAMEOFCOLLATERALISSUER\tCOLLATERALMATURITYDATE\tCUSIPMEMBER\tPRINCIPALAMOUNTTOTHENEARESTC\tVALUEOFCOLLATERALTOTHENEARESTC\tCTGRYINVESTMENTSRPRSNTSCOLLATE\n").unwrap();
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn filters_to_verified_series_and_preserves_exact_values_and_missing_fields() {
        let filings = parse_nmfp_archive(&synthetic_archive()).unwrap();
        assert_eq!(filings.len(), 1);
        assert_eq!(filings[0].report_date, "2026-10-31");
        assert_eq!(filings[0].holdings.len(), 1);
        let holding = &filings[0].holdings[0];
        let value = holding.value_with_sponsor_support.as_ref().unwrap();
        assert_eq!(value.source_text, "1000.25");
        assert_eq!(value.normalized, Money::from_minor(10_002_500));
        assert_eq!(holding.source_row_number, 2);
        assert_eq!(holding.legal_maturity_date.as_deref(), Some("2026-12-15"));
        assert_eq!(holding.daily_liquid_asset, Some(true));
        assert_eq!(holding.acquisition_date, None);
        assert!(holding.collateral.is_empty());
    }

    #[test]
    fn rejects_non_sec_dataset_url_and_requires_identifying_agent() {
        assert!(!allowed_dataset_url(
            "https://example.com/files/dera/data/form-n-mfp-data-sets/latest_nmfp.zip"
        ));
        assert!(matches!(
            SecClient::new("ReserveLedger"),
            Err(EdgarError::InvalidUserAgent)
        ));
        assert!(SecClient::new("ReserveLedger contact@example.org").is_ok());
    }

    #[test]
    fn refuses_modified_contents_at_an_immutable_path() {
        let dir =
            std::env::temp_dir().join(format!("reserveledger-edgar-test-{}", std::process::id()));
        let path = dir.join("artifact.zip");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, b"first").unwrap();
        assert!(write_once(&path, b"different").is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"first");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn repeated_snapshot_sync_reuses_the_original_manifest() {
        let dir = std::env::temp_dir().join(format!(
            "reserveledger-edgar-snapshot-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let url = "https://www.sec.gov/files/dera/data/form-n-mfp-data-sets/2026_10_nmfp.zip";
        let bytes = synthetic_archive();
        let first = store_snapshot(
            &dir,
            url,
            Some("application/zip".into()),
            Some("fixture-etag".into()),
            None,
            &bytes,
        )
        .unwrap();
        let second = store_snapshot(
            &dir,
            url,
            Some("application/zip".into()),
            Some("fixture-etag".into()),
            None,
            &bytes,
        )
        .unwrap();
        assert_eq!(first.manifest, second.manifest);
        assert_eq!(first.manifest_path, second.manifest_path);
        let _ = std::fs::remove_dir_all(dir);
    }
}
