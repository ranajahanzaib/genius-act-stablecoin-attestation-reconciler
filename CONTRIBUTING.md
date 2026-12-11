## Contributing

Contributions are welcome. For substantial changes, open an issue first to discuss the scope and approach.

## Development setup

Requirements are Node.js 22 or later, pnpm 10, and Rust stable with Cargo.

```sh
git clone https://github.com/ranajahanzaib/genius-act-stablecoin-attestation-reconciler.git
cd genius-act-stablecoin-attestation-reconciler
pnpm install --frozen-lockfile
pnpm dev
```

## Before submitting a change

- Run `pnpm lint`, `pnpm typecheck`, `pnpm test`, and `pnpm build` for frontend or cross-cutting changes.
- Run `cargo fmt --all`, `cargo test --workspace`, and `cargo clippy --workspace --all-targets -- -D warnings` for Rust changes.
- Add or update tests when behavior changes.
- Keep financial values exact and retain source, scope, and date information.
- Document behavior and limitations that affect users.

Open a pull request against `main` with a concise summary, relevant context, and the checks you ran. Use the pull request template to describe user-visible or data-model changes.
