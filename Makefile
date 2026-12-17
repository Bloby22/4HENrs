.PHONY: build test clippy fmt run clean

build:
	cargo build

test:
	cargo test

clippy:
	cargo clippy --all-targets -- -D warnings

fmt:
	cargo fmt --all

run:
	cargo run -- --help

clean:
	cargo clean
