# Creating `.pkg` packages

`ps4rs pkg create` packs a homebrew build directory into a single `.pkg`
file, `pkg list` shows what is inside and `pkg verify` re-checks every
digest.

```sh
cargo run -- pkg create ./build ./my-homebrew.pkg \
    --title-id CUSA12345 --name "My Homebrew" --version 01.00
cargo run -- pkg list ./my-homebrew.pkg
cargo run -- pkg verify ./my-homebrew.pkg
cargo run -- inspect-pkg ./my-homebrew.pkg
```

Options: `--publisher EP0001`, `--label LABEL` (defaults to the title) and
`--force` to overwrite an existing output file. Without `--force` an
existing `.pkg` is never overwritten.

## What goes in

Every regular file under the input directory, recursively, stored under its
relative path. Symlinks are rejected. If `sce_sys/param.sfo` is missing it
is generated from the title ID, title and version (`TITLE_ID`, `TITLE`,
`APP_VER`, `CATEGORY=gd`, `VERSION`, `ATTRIBUTE`); if it already exists its
`TITLE_ID` must match `--title-id`. Missing `eboot.bin` or
`sce_sys/icon0.png` produce warnings, not failures.

## Layout

```text
0x000  PKG header block (0x100 bytes, \x7fCNT magic, counts, offsets,
       36-byte content ID at 0x40)
       entry table (64 bytes per file: name offset/length, flags,
       body offset/size, SHA-256 of the body)
       name table (package-relative paths)
       file bodies, each 16-byte aligned, path-sorted
       trailer (magic + SHA-256 of everything before it)
```

Builds are deterministic: same input directory, same bytes. There are no
timestamps in the file.

## Scope

This is an **unsigned, unencrypted development package**: a packaging and
staging artifact for homebrew you built yourself. 4HEN-RS contains no Sony
keys, performs no signing and no DRM circumvention, so the result is not a
retail-installable package. `pkg verify` proves the file is byte-for-byte
what the builder wrote — nothing more, and it says so.
