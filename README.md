# ReserveLedger

**Every token. Every reserve. Every obligation.**

ReserveLedger is an evidence-first toolkit for reconciling stablecoin reserve disclosures, blockchain supply observations, reserve-fund holdings, and regulatory requirements. It keeps source values, measurement dates, scopes, and rule applicability explicit so unsupported comparisons remain visible.

> No financial conclusion without reconciliation. No regulatory finding without applicability. No finding without evidence.

![ReserveLedger Overview Dashboard](docs/screenshots/overview.png)

## Why ReserveLedger

Stablecoin issuers publish reserve disclosures on different schedules and scopes. Circle’s [transparency page](https://www.circle.com/transparency) and Tether’s [transparency page](https://tether.to/en/transparency/) use different reporting cadences, and money-market fund filings such as SEC Form N-MFP represent underlying fund holdings rather than direct issuer-level liabilities.

ReserveLedger preserves the dates, reporting scopes, and provenance reported by each source instead of interpolating missing periods or treating unverified inputs as zero:

- **Fixed-scale decimal arithmetic:** `Money` stores signed ten-thousandths in an `i128`; binary floating-point is never used.
- **Explicit comparability checks:** Reconciliations require matching scopes and `as-of` dates, returning `NOT_COMPARABLE` or `NOT_EVALUATED` when inputs are mismatched or missing.
- **Provenance-tracked SEC N-MFP ingestion:** Discovers and parses Form N-MFP datasets for Circle Reserve Fund series `S000077205` (registrant CIK `0000844779`), storing immutable, hash-addressed source artifacts and manifests.
- **Honest empty states:** The dashboard and API surface unconfigured or unsynchronized sources explicitly (`NOT_CONFIGURED`) rather than displaying placeholder financial figures.

## Project status

The repository currently includes a responsive Next.js dashboard, exact-decimal reserve and liability calculations, a local Axum API, and a Rust command-line tool. The SEC N-MFP adapter can download and parse the Circle Reserve Fund series and save immutable, hash-addressed source artifacts. The repository does not include downloaded financial data; parser tests use synthetic fixtures, and operational use requires validation against source archives. Circle and Tether report extraction, blockchain indexing, regulatory evaluation, and report generation are not implemented.

The application does not provide legal advice, certify reserve eligibility, or make compliance determinations. Findings require source-backed data, matching scope and measurement dates, and applicable rules.

## Showcase

### Web dashboard

| Reconciliation Workbench                                               | Evidence Library                                                                   |
| ---------------------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| ![Reconciliation Workbench](docs/screenshots/reconciliations.png)      | ![Evidence Library](docs/screenshots/evidence.png)                                 |
| _Scope- and date-aligned reconciliation rules and input requirements._ | _Source provenance tracking for Circle, Tether, SEC Form N-MFP, and Ethereum RPC._ |

### CLI & local API

![ReserveLedger CLI and API session](docs/screenshots/cli-api-demo.png)

## Architecture

ReserveLedger is organized as a pnpm + Cargo monorepo:

- `apps/web` — Static-exported Next.js 16 dashboard (`Overview`, `Reconciliations`, `Reserve assets`, `Filing calendar`, `Regulatory rules`, `Evidence library`)
- `apps/api` — Local Axum HTTP API (`reserveledger-api`) serving `/health`, `/v1/sources`, `/v1/reconcile/coverage`, and `/v1/sec/nmfp/filings`
- `crates/domain` — Fixed-scale `Money` type, `Eligibility`, `EvidenceRef`, and `reconcile` core arithmetic
- `crates/reconciliation` — Reconciliation orchestration and missing-evidence guards
- `crates/edgar` — SEC Form N-MFP dataset discovery, ZIP/CSV parsing, and immutable artifact storage
- `crates/cli` — Command-line tool (`reserveledger-cli`) for `sync` and `reconcile`

## Requirements

- Node.js 22 or later
- pnpm 10
- Rust stable and Cargo

## Run locally

Install dependencies and start the dashboard:

```sh
pnpm install --frozen-lockfile
pnpm dev
```

Open [http://localhost:3000](http://localhost:3000). The dashboard starts in an empty state and does not require credentials.

Run the API in a separate terminal:

```sh
cargo run -p reserveledger-api
```

The API listens on `127.0.0.1:8080` and exposes `/health`, `/v1/sources`, `/v1/reconcile/coverage`, and `/v1/sec/nmfp/filings`. The SEC endpoint serves the latest locally stored parsed filing after the API starts. Set `RESERVELEDGER_ARTIFACT_DIR` to change the artifact directory; the default is `data/artifacts/sec-nmfp`. If no parsed SEC artifact is available, the endpoint returns `503 NOT_CONFIGURED`.

## SEC data synchronization

The SEC adapter discovers the latest Form N-MFP dataset from the [official SEC dataset page](https://www.sec.gov/data-research/sec-markets-data/dera-form-n-mfp-data-sets), applies request pacing and archive limits, and filters filings for Circle Reserve Fund series `S000077205` and registrant CIK `0000844779`. It stores the original ZIP, parsed JSON, and a provenance manifest under `data/artifacts/sec-nmfp/`.

Set `SEC_USER_AGENT` to the application name and a real contact email before syncing, as required by the [SEC’s automated access guidance](https://www.sec.gov/about/developer-resources). For example, replace the address below with an address you monitor:

```sh
SEC_USER_AGENT='ReserveLedger/0.1.0 contact@example.org' pnpm sync
```

The example address is a placeholder. SEC artifacts and other financial data are excluded from version control.

## CLI & API usage

### Exact reconciliation (CLI)

```sh
cargo run -p reserveledger-cli -- reconcile \
  --reserves 45200000000.0000 \
  --liabilities 45198500000.5000 \
  --reserve-scope issuer-usdc \
  --liability-scope issuer-usdc \
  --reserve-as-of 2026-01-31 \
  --liability-as-of 2026-01-31
```

Output:

```json
{
  "liability_amount": "45198500000.5000",
  "reserve_amount": "45200000000.0000",
  "shortfall": "0.0000",
  "status": "EVALUATED",
  "surplus": "1499999.5000"
}
```

The reconciliation command accepts exact decimal amounts (up to 4 fractional digits) and requires matching scopes and `as-of` dates. It reports arithmetic only; it does not determine asset eligibility or regulatory compliance.

### Coverage check (API)

```sh
curl -s -X POST http://127.0.0.1:8080/v1/reconcile/coverage \
  -H "Content-Type: application/json" \
  -d '{"reserve_amount":"99.0000","liability_amount":"100.0000","reserve_scope":"issuer-usdc","liability_scope":"issuer-usdc","reserve_as_of":"2026-01-31","liability_as_of":"2026-01-31"}'
```

Output:

```json
{
  "status": "EVALUATED",
  "reserve_amount": "99.0000",
  "liability_amount": "100.0000",
  "surplus": "0.0000",
  "shortfall": "1.0000"
}
```

## Testing and verification

```sh
pnpm lint
pnpm typecheck
pnpm test
pnpm build
cargo test --workspace
```

## Documentation

- [Architecture](docs/architecture.md)
- [Financial methodology](docs/methodology.md)
- [Security and known limitations](docs/security.md)
- [Deployment](docs/deployment.md)
- [Source registry](data/manifests/sources.json)
- [Contributing](CONTRIBUTING.md)
- [Security policy](.github/SECURITY.md)

## License & Custom Work

[![Hire me](https://img.shields.io/badge/Open%20to%20work-work%40withrana.com-brightgreen)](mailto:work@withrana.com) [![LinkedIn](https://img.shields.io/badge/LinkedIn-workwithrana-0A66C2?style=flat&logo=linkedin&logoColor=white)](https://www.linkedin.com/in/workwithrana)
[![Upwork](https://img.shields.io/badge/Upwork-Hire%20Me-14A800?style=flat&logo=upwork&logoColor=white)](https://www.upwork.com/freelancers/~01bbcf6edb91a8df5f)
[![Contra](https://img.shields.io/badge/Contra-Hire%20Me-000000?style=flat)](https://contra.com/ranajahanzaib/)

**License:** MIT, see [LICENSE](LICENSE). Free for personal, academic, and commercial use.

**Author:** Rana Jahanzaib

**Need this built for your stack?** Email me what you're working on: work@withrana.com
