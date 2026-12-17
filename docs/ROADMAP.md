# Roadmap

## 0.1 (this structure)

- [x] Single package, everything under `src/` subfolders (cli / core / formats / fs / net / report / util)
- [x] `docs/`, `config/`, `.cargo/`, `Justfile`, `rustfmt.toml`, GPL licence
- [x] Title ID and firmware version handling
- [x] ELF64 and PKG header inspection
- [x] Save-backup manifests with checksums and verification
- [x] Trophy tracking model
- [x] Config file, log parsing, project scaffolding
- [x] LAN service probing

## Next

- [x] `param.sfo` metadata reader for homebrew packages you built
- [x] Save backup rotation planning (keep N newest manifests, dry run)
- [x] Trophy list import/export as JSON
- [x] LAN subnet candidate listing (probing stays explicit, one target)
- [ ] mDNS discovery of consoles on the LAN
- [ ] Shell completions for the CLI

## Explicitly out of scope

- Exploits, HEN payloads or jailbreak tooling
- Decrypting or extracting retail packages
- Anything involving other people's consoles or accounts
