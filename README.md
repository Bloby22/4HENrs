# ps4rs

A large Rust toolkit structure for PlayStation 4 homebrew **development and
console management** — written in Rust (`rs`), named for the PS4.

> Scope: developer utilities only. ps4rs inspects files you already have,
> organises your own save backups, validates homebrew project metadata and
> probes services on your own LAN. It contains **no exploit, no HEN payload,
> no decryption keys and no DRM circumvention**.

## Build and test

```sh
cargo test
cargo run -- --help
# or, with just:  just check
```

No external dependencies: the whole crate builds with the Rust standard
library only.

## Commands

```text
ps4rs title validate CUSA12345
ps4rs firmware compare 9.00 11.00
ps4rs checksum <file>
ps4rs inspect-elf <file>
ps4rs inspect-pkg <file>
ps4rs manifest create <dir> <out.ps4manifest>
ps4rs manifest verify <dir> <in.ps4manifest>
ps4rs scaffold <name> <dir>
ps4rs config init <path>
ps4rs probe <host:port>
```

## License

GPL-3.0-or-later — see `LICENSE`.
