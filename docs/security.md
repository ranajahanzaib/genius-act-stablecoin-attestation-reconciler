# Security and known limitations

## Current safeguards

- SEC requests are restricted to HTTPS on `www.sec.gov` and the N-MFP dataset path.
- Requests are paced, time-limited, and bounded by a response-size limit.
- ZIP archives have entry-count and expanded-size limits. The parser reads recognized tables without extracting archive paths to disk.
- Source archives and parsed snapshots are SHA-256 addressed. Existing artifacts cannot be silently overwritten.
- Monetary values use exact decimal parsing. Missing data is not converted to zero.
- The API binds to loopback by default and does not expose credentials to the static frontend.

## Operational guidance

Treat public PDFs, filings, HTML, and extracted text as untrusted input. Keep source-provider credentials in the native service environment. Do not commit `.env` files, access tokens, private keys, or downloaded source artifacts. Use a real contact email in `SEC_USER_AGENT` when making SEC requests.

## Limitations

The SEC adapter is limited to the configured N-MFP dataset and Circle Reserve Fund series. The repository does not yet implement PDF parsing, blockchain RPC ingestion, authenticated review or administrative operations, or production deployment controls. It does not provide general SSRF protection, XML document processing, or a hardened multi-user service. Do not expose the local API directly to an untrusted network.

Source contents and extracted values are not independently verified by the software. Review evidence and source context before relying on a result.
