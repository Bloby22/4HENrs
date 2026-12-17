# File formats

## Save manifest (`.ps4manifest`)

```text
# ps4rs-manifest v1
<fnv1a64-hex>\t<size-bytes>\t<relative/path>
```

Paths use `/` separators and are sorted. FNV-1a is an integrity check for
your own backups, not a security signature.

## Config (`ps4rs.toml`)

Flat `key = "value"` subset of TOML:

```toml
host = "192.168.1.100"
port = 8080
profile = "default"
```

Unknown keys are preserved verbatim.

## Headers inspected

- **ELF64**: magic, class, endianness, `e_type`, `e_machine`, entry point,
  program/section header counts.
- **PKG**: `\x7fCNT` magic, type, file/entry counts, body offset/size and
  the plaintext content ID (from which the title ID is derived).

## `param.sfo` (PSF)

Plaintext metadata written by a homebrew build: `\0PSF` magic, a key
table and a data table. `ps4rs inspect-sfo <file>` prints every entry;
text values are shown as text, 32-bit integers as numbers.

## Development `.pkg` packages

`ps4rs pkg create <dir> <out.pkg> --title-id CUSA12345 --name "My Homebrew"`
packs a build directory into an unsigned, unencrypted development package
(header, entry table with per-file SHA-256, name table, aligned file bodies,
trailer digest; `sce_sys/param.sfo` generated when missing). See
[PKG.md](PKG.md) for the layout and scope.
