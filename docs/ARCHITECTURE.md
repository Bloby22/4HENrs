# Architecture

ps4rs is a single Cargo package with everything under `src/`, split into
subfolder packages, using six direct crates: `sha2`, `hex`, `base64`,
`serde`, `serde_json` and `walkdir`.

| Path | Role |
|---|---|
| `src/core/` | Pure logic: title IDs, firmware versions, ELF/PKG header parsing, checksums, save manifests, trophies, config, logs, scaffolding |
| `src/cli/` | `--help` text and output formatting for the binary |
| `src/formats/` | `param.sfo` (PSF) metadata reader |
| `src/fs/` | Recursive walks (`walkdir`) and backup rotation planning (dry run) |
| `src/net/` | The only module that touches the network: TCP connect + banner read, plus subnet candidate listing |
| `src/report/` | JSON trophy reports (`serde` / `serde_json`) |
| `src/util/` | SHA-256 (`sha2`), hex/base64 encodings, human-readable sizes |
| `src/main.rs` | Thin `ps4rs` binary wiring the packages to subcommands |
| `src/lib.rs` | Crate root re-exporting every `src/` package |

## Design rules

1. **Headers only.** ELF and PKG support reads fixed-size plaintext headers.
   No decryption, no extraction, no keys.
2. **No payloads.** Nothing in this crate sends code to a console.
   `probe` connects, reads a banner and disconnects.
3. **Few, boring packages.** Argument and config parsing stay hand-rolled;
   crypto, JSON and directory walking use the audited crates above.
4. **No unsafe.** The crate forbids `unsafe_code`.
5. **Tested parsers.** Every parser ships with unit tests using synthetic
   inputs, plus integration tests across modules and the CLI binary.
