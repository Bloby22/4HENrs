# ps4rs task runner — https://github.com/casey/just
# Run `just` to list recipes, `just check` before committing.

default:
    @just --list

build:
    cargo build

release:
    cargo build --release

test:
    cargo test

clippy:
    cargo clippy --all-targets -- -D warnings

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

check: fmt-check clippy test

run *args:
    cargo run -- {{args}}

clean:
    cargo clean
