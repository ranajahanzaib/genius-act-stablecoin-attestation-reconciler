use axum::extract::State;
use axum::{
    Json, Router,
    extract::DefaultBodyLimit,
    http::{HeaderValue, Method, StatusCode, header::CONTENT_TYPE},
    routing::{get, post},
};
use reserveledger_domain::{Money, reconcile};
use reserveledger_edgar::FundFiling;
use serde::{Deserialize, Serialize};
use std::{env, path::Path};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

#[derive(Serialize)]
struct Health {
    status: &'static str,
    service: &'static str,
    financial_data: &'static str,
}
#[derive(Clone)]
struct AppState {
    sec_filings: Option<Vec<FundFiling>>,
}
async fn health(State(state): State<AppState>) -> Json<Health> {
    Json(Health {
        status: "ok",
        service: "reserveledger-api",
        financial_data: if state.sec_filings.is_some() {
            "sec-nmfp-loaded"
        } else {
            "not-configured"
        },
    })
}
async fn sec_filings_endpoint(
    State(state): State<AppState>,
) -> Result<Json<Vec<FundFiling>>, (StatusCode, Json<serde_json::Value>)> {
    state.sec_filings.map(Json).ok_or_else(|| (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(serde_json::json!({"status":"NOT_CONFIGURED","reason":"No SEC N-MFP artifacts are available. Run the CLI sync with an identifying SEC_USER_AGENT."})),
    ))
}
async fn sources() -> Json<Vec<serde_json::Value>> {
    Json(vec![
        serde_json::json!({"id":"circle-transparency","url":"https://www.circle.com/transparency","cadence":"monthly","status":"source-available","data_ingested":false}),
        serde_json::json!({"id":"tether-transparency","url":"https://tether.to/en/transparency/","cadence":"quarterly","status":"source-available","data_ingested":false}),
        serde_json::json!({"id":"sec-nmfp-usdxx","series":"S000077205","cik":"0000844779","status":"not-synced"}),
        serde_json::json!({"id":"ethereum-archive-rpc","status":"not-configured"}),
    ])
}
#[derive(Deserialize)]
struct CoverageRequest {
    reserve_amount: Option<String>,
    liability_amount: Option<String>,
    reserve_scope: String,
    liability_scope: String,
    reserve_as_of: String,
    liability_as_of: String,
}
#[derive(Serialize)]
#[serde(tag = "status", rename_all = "SCREAMING_SNAKE_CASE")]
enum CoverageResponse {
    NotComparable {
        reason: &'static str,
    },
    NotEvaluated {
        reason: &'static str,
    },
    Evaluated {
        reserve_amount: String,
        liability_amount: String,
        surplus: String,
        shortfall: String,
    },
}
async fn coverage(
    Json(input): Json<CoverageRequest>,
) -> Result<Json<CoverageResponse>, (StatusCode, Json<serde_json::Value>)> {
    if input.reserve_scope.trim().is_empty()
        || input.liability_scope.trim().is_empty()
        || input.reserve_as_of.trim().is_empty()
        || input.liability_as_of.trim().is_empty()
    {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({"error":"scope and as-of fields are required"})),
        ));
    }
    if input.reserve_scope != input.liability_scope || input.reserve_as_of != input.liability_as_of
    {
        return Ok(Json(CoverageResponse::NotComparable {
            reason: "Amounts must have matching scope and as-of dates.",
        }));
    }
    let parse = |value: Option<String>| -> Result<Option<Money>, &'static str> {
        value.map(|s| Money::parse_decimal(&s)).transpose()
    };
    let reserves = parse(input.reserve_amount).map_err(|e| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({"error":e})),
        )
    })?;
    let liabilities = parse(input.liability_amount).map_err(|e| {
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(serde_json::json!({"error":e})),
        )
    })?;
    let Some(result) = reconcile(reserves, liabilities) else {
        return Ok(Json(CoverageResponse::NotEvaluated {
            reason: "Both reserve and liability amounts are required.",
        }));
    };
    Ok(Json(CoverageResponse::Evaluated {
        reserve_amount: result.reserves.decimal_string(),
        liability_amount: result.liabilities.decimal_string(),
        surplus: result.surplus.decimal_string(),
        shortfall: result.shortfall.decimal_string(),
    }))
}
#[tokio::main]
async fn main() {
    let artifact_directory = env::var_os("RESERVELEDGER_ARTIFACT_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| "data/artifacts/sec-nmfp".into());
    let sec_filings = load_latest_sec_filings(&artifact_directory);
    let state = AppState { sec_filings };
    let cors = CorsLayer::new()
        .allow_origin(HeaderValue::from_static("http://localhost:3000"))
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([CONTENT_TYPE]);
    let app = Router::new()
        .route("/health", get(health))
        .route("/v1/sec/nmfp/filings", get(sec_filings_endpoint))
        .route("/v1/sources", get(sources))
        .route("/v1/reconcile/coverage", post(coverage))
        .with_state(state)
        .layer(DefaultBodyLimit::max(32 * 1024))
        .layer(cors)
        .layer(TraceLayer::new_for_http());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .expect("bind API listener");
    axum::serve(listener, app).await.expect("serve API");
}

fn load_latest_sec_filings(directory: &Path) -> Option<Vec<FundFiling>> {
    let candidates = std::fs::read_dir(directory)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with("-parser-1.json"))
        })
        .collect::<Vec<_>>();
    candidates
        .into_iter()
        .filter_map(|path| {
            std::fs::read(path)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Vec<FundFiling>>(&bytes).ok())
                .and_then(|filings| {
                    filings
                        .into_iter()
                        .max_by(|a, b| a.report_date.cmp(&b.report_date))
                        .map(|latest| (latest.report_date.clone(), latest))
                })
        })
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, latest)| vec![latest])
}
