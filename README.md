<div align="center">

# 🎮 4HEN-RS

**A Rust toolkit for PS4 homebrew development and console management.**

[![CI](https://github.com/Bloby22/4HEN-RS/actions/workflows/ci.yml/badge.svg)](https://github.com/Bloby22/4HEN-RS/actions/workflows/ci.yml)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.84%2B-orange.svg?logo=rust)](https://www.rust-lang.org)
[![Version](https://img.shields.io/badge/version-0.1.0-informational.svg)](Cargo.toml)
[![Dependencies](https://img.shields.io/badge/dependencies-6-blue.svg)](Cargo.toml)
[![Unsafe](https://img.shields.io/badge/unsafe-forbidden-red.svg)](Cargo.toml)
[![Last commit](https://img.shields.io/github/last-commit/Bloby22/4HEN-RS.svg)](https://github.com/Bloby22/4HEN-RS/commits/main)
[![Stars](https://img.shields.io/github/stars/Bloby22/4HEN-RS.svg?style=social)](https://github.com/Bloby22/4HEN-RS/stargazers)

</div>

> **Scope:** developer utilities only. 4HEN-RS inspects files you already
> have, organises your own save backups, validates homebrew project metadata
> and probes services on your own LAN. It contains **no exploit, no HEN
> payload, no decryption keys and no DRM circumvention**.

## ✨ Features

| Area | What it does |
| --- | --- |
| 🏷️ Title IDs | Parse and validate IDs like `CUSA12345` |
| 🔢 Firmware | Parse and compare versions like `9.00` vs `11.00` |
| 📦 Packages | Build, list and verify unsigned dev `.pkg` files; inspect ELF64, PKG headers and `param.sfo` |
| 🔐 Checksums | FNV-1a, CRC-32 and SHA-256 (`sha2`) for console files |
| 🗄️ Backups | List save-backup manifests and plan rotation (dry run) |
| 🧾 Reports | Trophy lists as JSON (`serde` / `serde_json`) |
| 💾 Saves | Create and verify save-backup manifests |
| 🏆 Trophies | Parse trophy records |
| 🛠️ Scaffolding | Generate a homebrew project skeleton |
| 🌐 LAN probe | Read-only TCP connect + banner check on your own network |

- **6 direct packages** — `sha2`, `hex`, `base64`, `serde`, `serde_json`, `walkdir`
- **`unsafe` forbidden** and Clippy pedantic lints enabled
- **78 tests** covering the library and the CLI

## 🚀 Quick start

```sh
git clone https://github.com/Bloby22/4HEN-RS.git
cd 4HEN-RS
cargo test
cargo run -- --help
# or, with just:  just check
```

Requires Rust **1.84+** (edition 2021).

## 💻 Commands

```text
ps4rs title validate CUSA12345
ps4rs firmware compare 9.00 11.00
ps4rs checksum <file>
ps4rs sha256 <file>
ps4rs inspect-elf <file>
ps4rs inspect-pkg <file>
ps4rs pkg create <dir> <out.pkg> --title-id CUSA12345 --name "My Homebrew"
ps4rs pkg list <file.pkg>
ps4rs pkg verify <file.pkg>
ps4rs inspect-sfo <file>
ps4rs manifest create <dir> <out.ps4manifest>
ps4rs manifest verify <dir> <in.ps4manifest>
ps4rs backup list <dir>
ps4rs backup rotate <dir> <keep>
ps4rs scaffold <name> <dir>
ps4rs config init <path>
ps4rs probe <host:port>
```

## 📚 Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Configuration](docs/CONFIG.md)
- [Development](docs/DEVELOPMENT.md)
- [Formats](docs/FORMATS.md)
- [Roadmap](docs/ROADMAP.md)

## ⚠️ Disclaimer

4HENrs is an independent, unofficial project. It is not affiliated with,
endorsed by, or sponsored by Sony Interactive Entertainment. PlayStation and
PS4 are trademarks of their respective owners.

This software is provided for homebrew development, research, and managing
your own files and console. Use it only with content and hardware you own or
are authorized to use, and keep backups of anything important. Packages
created by 4HENrs are unsigned development packages, not retail-installable
PS4 packages.

The software is provided "as is", without warranty of any kind. The authors
are not responsible for data loss, console problems, or other damage resulting
from its use. You use 4HENrs entirely at your own risk.

## 📄 License

GPL-3.0-or-later — see [`LICENSE`](LICENSE).
