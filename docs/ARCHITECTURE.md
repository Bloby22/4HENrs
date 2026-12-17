# Architecture

ps4rs is a single Cargo package with everything under `src/` and zero
external dependencies.

| Path | Role |
|---|---|
| `src/core/` | Pure logic: title IDs, firmware versions, ELF/PKG header parsing, checksums, save manifests, trophies, config, logs, scaffolding |
| `src/net/` | The only module that touches the network: TCP connect + banner read on the user's LAN |
| `src/main.rs` | Thin `ps4rs` binary wiring core + net to subcommands |
| `src/lib.rs` | Crate root re-exporting `core` and `net` |

## Design rules

1. **Headers only.** ELF and PKG support reads fixed-size plaintext headers.
   No decryption, no extraction, no keys.
2. **No payloads.** Nothing in this crate sends code to a console.
   `probe` connects, reads a banner and disconnects.
3. **Std only.** Hand-rolled argument parsing, config parsing and checksums
   keep the build reproducible offline.
4. **No unsafe.** The crate forbids `unsafe_code`.
5. **Tested parsers.** Every parser ships with unit tests using synthetic
   inputs, plus integration tests across modules and the CLI binary.
