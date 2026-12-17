# Development

Requirements: a stable Rust toolchain (see `rust-version` in
`Cargo.toml`). No external crates — the build uses only `std`.

## Common tasks

With [just](https://github.com/casey/just):

```sh
just            # list recipes
just check      # fmt-check + clippy + test
just run --help # run the CLI
```

Without just, the same steps are plain Cargo commands:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Formatting rules live in `rustfmt.toml`; project-local Cargo aliases
(`cargo t`, `cargo lint`) live in `.cargo/config.toml`.
