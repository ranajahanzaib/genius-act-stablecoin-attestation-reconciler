# Architecture

ReserveLedger combines a static Next.js dashboard with Rust ingestion, domain, reconciliation, and API components. The Axum API reads local SEC artifacts at startup and serves metadata, parsed filings, and exact-amount reconciliation.

## Implemented data flow

The SEC adapter discovers the latest N-MFP archive from the SEC dataset page, validates that download and archive entries are within configured limits, parses submission and portfolio tables, and selects filings for Circle Reserve Fund series `S000077205` and registrant CIK `0000844779`. Each normalized amount retains its source text; each holding and collateral row retains its original table row number. The adapter stores the source ZIP, parsed JSON, and a manifest containing its URL, checksum, MIME type, retrieval metadata, parser version, and reporting periods.

The API loads the latest locally available parsed filing when it starts. It does not fetch source data itself. The CLI performs SEC synchronization and exact-decimal reserve-versus-liability arithmetic.

## Domain boundaries

Money uses a fixed-scale integer representation. Missing financial values remain absent, and reconciliation requires both amounts plus matching scope and as-of dates. A computed surplus is arithmetic output; it does not establish reserve eligibility or compliance.

Issuer reserve reports, token supply, and money-market-fund holdings remain separate evidence. Fund holdings are not added to an issuer’s fund-share asset. Regulatory conclusions require an implemented rule, issuer applicability, and dated evidence.

## Current limitations

Circle and Tether report parsing, blockchain indexing, sanctions ingestion, persistent analytical storage, regulatory evaluation, authenticated review workflows, exports, and hosted deployment are not implemented. The dashboard displays these areas as unavailable or not ingested. No source dataset is bundled.
