# Roadmap

## 0.1 (this structure)

- [x] Single package, everything under `src/` (core / net / cli), std-only
- [x] `docs/`, `config/`, `.cargo/`, `Justfile`, `rustfmt.toml`, GPL licence
- [x] Title ID and firmware version handling
- [x] ELF64 and PKG header inspection
- [x] Save-backup manifests with checksums and verification
- [x] Trophy tracking model
- [x] Config file, log parsing, project scaffolding
- [x] LAN service probing

## Next

- [ ] `param.sfo` metadata reader for homebrew packages you built
- [ ] Save backup rotation (keep N newest manifests)
- [ ] Trophy list import/export as JSON
- [ ] mDNS discovery of consoles on the LAN
- [ ] Shell completions for the CLI

## Explicitly out of scope

- Exploits, HEN payloads or jailbreak tooling
- Decrypting or extracting retail packages
- Anything involving other people's consoles or accounts
