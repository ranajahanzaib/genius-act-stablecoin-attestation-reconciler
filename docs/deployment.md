# Deployment

## Local development

Install the pinned dependencies and start the dashboard:

```sh
pnpm install --frozen-lockfile
pnpm dev
```

The dashboard is available at [http://localhost:3000](http://localhost:3000). It starts without external credentials.

Start the API separately:

```sh
cargo run -p reserveledger-api
```

The API binds to `127.0.0.1:8080`. It reads parsed SEC artifacts from `data/artifacts/sec-nmfp/` at startup by default. Set `RESERVELEDGER_ARTIFACT_DIR` to use another directory. Restart the API after synchronizing artifacts to reload them.

## SEC synchronization

Set `SEC_USER_AGENT` in the shell running the CLI to an application identifier followed by a monitored contact email. Do not commit `.env` files or place credentials in frontend variables. SEC source archives and parsed artifacts are stored locally and excluded from version control.

```sh
SEC_USER_AGENT='ReserveLedger/0.1.0 contact@example.org' pnpm sync
```

Replace the example email address with a real contact address before making requests.

## Static export

`pnpm build` exports the Next.js frontend to `apps/web/out`. The static bundle does not include the Rust API or local evidence artifacts. Host the API in a separate native environment if API functionality is required.

## Cloud deployment status

The instructions above cover local development only. Production hosting configuration, Cloudflare bindings, a managed database, secret provisioning, and a deployment workflow are not included.
