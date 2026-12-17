//! Reader for `param.sfo` (PSF) metadata files.
//!
//! Layout (all integers little-endian): a 20-byte header (`\0PSF` magic,
//! version, key-table offset, data-table offset, entry count), then one
//! 16-byte index entry per key (key offset, format, used length, allocated
//! length, data offset). Keys are NUL-terminated strings in the key table;
//! values live in the data table. Only plaintext metadata is read — this
//! is the file a homebrew build writes next to its own package.

use crate::core::error::{Error, Result};

/// PSF magic bytes.
pub const MAGIC: [u8; 4] = [0, b'P', b'S', b'F'];
const HEADER_LEN: usize = 20;
const INDEX_ENTRY_LEN: usize = 16;
/// Format tag used for 32-bit integer values.
const FMT_INT: u16 = 0x0404;

/// One `param.sfo` value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SfoValue {
    /// UTF-8 text (trailing NUL padding removed).
    Text(String),
    /// 32-bit integer.
    Integer(u32),
    /// Anything else, kept as raw bytes.
    Binary(Vec<u8>),
}

impl std::fmt::Display for SfoValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Text(text) => write!(f, "{text}"),
            Self::Integer(value) => write!(f, "{value}"),
            Self::Binary(bytes) => write!(f, "<{} bytes>", bytes.len()),
        }
    }
}

/// One key/value pair from a `param.sfo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SfoEntry {
    /// Key name, e.g. `TITLE_ID`.
    pub key: String,
    /// Raw format tag from the index.
    pub format: u16,
    /// Decoded value.
    pub value: SfoValue,
}

/// A parsed `param.sfo` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParamSfo {
    /// Format version from the header (usually `0x0001_0100`).
    pub version: u32,
    /// Entries in file order.
    pub entries: Vec<SfoEntry>,
}

fn u16_at(data: &[u8], offset: usize) -> Result<u16> {
    let bytes = data
        .get(offset..offset + 2)
        .ok_or(Error::Truncated { needed: offset + 2, got: data.len() })?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn u32_at(data: &[u8], offset: usize) -> Result<u32> {
    let bytes = data
        .get(offset..offset + 4)
        .ok_or(Error::Truncated { needed: offset + 4, got: data.len() })?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn usize_at(data: &[u8], offset: usize) -> Result<usize> {
    usize::try_from(u32_at(data, offset)?)
        .map_err(|_| Error::InvalidFormat("offset does not fit in usize".into()))
}

impl ParamSfo {
    /// Parse a complete `param.sfo` file held in memory.
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < HEADER_LEN {
            return Err(Error::Truncated { needed: HEADER_LEN, got: data.len() });
        }
        if data[..4] != MAGIC {
            return Err(Error::InvalidFormat("missing \\0PSF magic".into()));
        }
        let version = u32_at(data, 4)?;
        let key_table = usize_at(data, 8)?;
        let data_table = usize_at(data, 12)?;
        let count = usize_at(data, 16)?;
        let index_end = HEADER_LEN
            .checked_add(count.saturating_mul(INDEX_ENTRY_LEN))
            .ok_or_else(|| Error::InvalidFormat("entry count overflow".into()))?;
        if data.len() < index_end {
            return Err(Error::Truncated { needed: index_end, got: data.len() });
        }

        let mut entries = Vec::with_capacity(count);
        for i in 0..count {
            let at = HEADER_LEN + i * INDEX_ENTRY_LEN;
            let key_offset = usize::from(u16_at(data, at)?);
            let format = u16_at(data, at + 2)?;
            let used_len = usize_at(data, at + 4)?;
            let data_offset = usize_at(data, at + 12)?;

            let key_start = key_table
                .checked_add(key_offset)
                .ok_or_else(|| Error::InvalidFormat("key offset overflow".into()))?;
            let key_bytes = data
                .get(key_start..)
                .ok_or(Error::Truncated { needed: key_start + 1, got: data.len() })?;
            let key_end = key_bytes
                .iter()
                .position(|b| *b == 0)
                .ok_or_else(|| Error::InvalidFormat("unterminated key in param.sfo".into()))?;
            let key = String::from_utf8_lossy(&key_bytes[..key_end]).into_owned();

            let value_start = data_table
                .checked_add(data_offset)
                .ok_or_else(|| Error::InvalidFormat("data offset overflow".into()))?;
            let value_end = value_start
                .checked_add(used_len)
                .ok_or_else(|| Error::InvalidFormat("value length overflow".into()))?;
            let raw = data
                .get(value_start..value_end)
                .ok_or(Error::Truncated { needed: value_end, got: data.len() })?;

            let value = if format == FMT_INT && raw.len() == 4 {
                SfoValue::Integer(u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
            } else if let Ok(text) = std::str::from_utf8(raw) {
                SfoValue::Text(text.trim_end_matches('\0').to_owned())
            } else {
                SfoValue::Binary(raw.to_vec())
            };
            entries.push(SfoEntry { key, format, value });
        }
        Ok(Self { version, entries })
    }

    /// Look up a key, e.g. `TITLE_ID` or `APP_VER`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&SfoValue> {
        self.entries.iter().find(|entry| entry.key == key).map(|entry| &entry.value)
    }

    /// Look up a key and return it as text when it is one.
    #[must_use]
    pub fn get_text(&self, key: &str) -> Option<&str> {
        match self.get(key) {
            Some(SfoValue::Text(text)) => Some(text),
            _ => None,
        }
    }

    /// Serialise entries into a `param.sfo` file.
    ///
    /// Entries are written sorted by key (the order PSF readers expect),
    /// text values are NUL-terminated and every value is padded to a
    /// 4-byte boundary in the data table. Duplicate or empty keys and keys
    /// containing NUL are rejected. This is the writer the package builder
    /// uses to generate `sce_sys/param.sfo` for a homebrew build.
    pub fn build(entries: &[(String, SfoValue)]) -> Result<Vec<u8>> {
        if entries.is_empty() {
            return Err(Error::InvalidFormat("param.sfo needs at least one entry".into()));
        }
        let mut sorted: Vec<&(String, SfoValue)> = entries.iter().collect();
        sorted.sort_by(|a, b| a.0.cmp(&b.0));
        for pair in sorted.windows(2) {
            if pair[0].0 == pair[1].0 {
                return Err(Error::InvalidFormat(format!("duplicate param.sfo key {}", pair[0].0)));
            }
        }

        let mut keys = Vec::new();
        let mut key_offsets = Vec::with_capacity(sorted.len());
        for (key, _) in &sorted {
            if key.is_empty() || key.contains('\0') || !key.is_ascii() {
                return Err(Error::InvalidFormat(format!("invalid param.sfo key {key:?}")));
            }
            key_offsets
                .push(u16::try_from(keys.len()).map_err(|_| {
                    Error::InvalidFormat("param.sfo key table is too large".into())
                })?);
            keys.extend_from_slice(key.as_bytes());
            keys.push(0);
        }

        let mut values = Vec::new();
        let mut index = Vec::with_capacity(sorted.len());
        for ((_, value), key_offset) in sorted.iter().zip(key_offsets) {
            let (format, raw): (u16, Vec<u8>) = match value {
                SfoValue::Text(text) => {
                    let mut bytes = text.as_bytes().to_vec();
                    bytes.push(0);
                    (0x0204, bytes)
                }
                SfoValue::Integer(number) => (FMT_INT, number.to_le_bytes().to_vec()),
                SfoValue::Binary(bytes) => (0x0004, bytes.clone()),
            };
            let used = u32::try_from(raw.len())
                .map_err(|_| Error::InvalidFormat("param.sfo value is too large".into()))?;
            let allocated = used.div_ceil(4) * 4;
            let data_offset = u32::try_from(values.len())
                .map_err(|_| Error::InvalidFormat("param.sfo data table is too large".into()))?;
            index.push((key_offset, format, used, allocated, data_offset));
            values.extend_from_slice(&raw);
            values.resize(values.len() + (allocated - used) as usize, 0);
        }

        let key_table = HEADER_LEN + sorted.len() * INDEX_ENTRY_LEN;
        // The data table starts on a 4-byte boundary after the key table.
        let data_table = (key_table + keys.len()).div_ceil(4) * 4;
        let to_u32 = |value: usize| {
            u32::try_from(value)
                .map_err(|_| Error::InvalidFormat("param.sfo table is too large".into()))
        };
        let mut out = Vec::with_capacity(data_table + values.len());
        out.extend_from_slice(&MAGIC);
        for field in
            [0x0001_0100_u32, to_u32(key_table)?, to_u32(data_table)?, to_u32(sorted.len())?]
        {
            out.extend_from_slice(&field.to_le_bytes());
        }
        for (key_offset, format, used, allocated, data_offset) in index {
            out.extend_from_slice(&key_offset.to_le_bytes());
            out.extend_from_slice(&format.to_le_bytes());
            out.extend_from_slice(&used.to_le_bytes());
            out.extend_from_slice(&allocated.to_le_bytes());
            out.extend_from_slice(&data_offset.to_le_bytes());
        }
        out.extend_from_slice(&keys);
        out.resize(data_table, 0);
        out.extend_from_slice(&values);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::{ParamSfo, SfoValue, MAGIC};

    /// Build a synthetic param.sfo with a text and an integer entry.
    fn sample() -> Vec<u8> {
        let keys: &[u8] = b"TITLE_ID\0APP_VER\0CATEGORY\0";
        // TITLE_ID=CUSA12345, APP_VER=01.00, CATEGORY=7 (integer)
        let values: Vec<u8> =
            [b"CUSA12345\0\0\0".as_slice(), b"01.00\0\0\0".as_slice(), &[7, 0, 0, 0]].concat();
        let key_table = 20 + 3 * 16;
        let data_table = key_table + keys.len();
        let mut out = Vec::new();
        out.extend_from_slice(&MAGIC);
        out.extend_from_slice(&0x0001_0100_u32.to_le_bytes());
        out.extend_from_slice(&u32::try_from(key_table).unwrap().to_le_bytes());
        out.extend_from_slice(&u32::try_from(data_table).unwrap().to_le_bytes());
        out.extend_from_slice(&3_u32.to_le_bytes());
        // (key offset, format, used len, allocated len, data offset)
        let index: [(u16, u16, u32, u32, u32); 3] =
            [(0, 0x0204, 10, 12, 0), (9, 0x0204, 6, 8, 12), (17, 0x0404, 4, 4, 20)];
        for (key_off, fmt, used, allocated, data_off) in index {
            out.extend_from_slice(&key_off.to_le_bytes());
            out.extend_from_slice(&fmt.to_le_bytes());
            out.extend_from_slice(&used.to_le_bytes());
            out.extend_from_slice(&allocated.to_le_bytes());
            out.extend_from_slice(&data_off.to_le_bytes());
        }
        out.extend_from_slice(keys);
        out.extend_from_slice(&values);
        out
    }

    #[test]
    fn parses_text_and_integer_entries() {
        let sfo = ParamSfo::parse(&sample()).unwrap();
        assert_eq!(sfo.entries.len(), 3);
        assert_eq!(sfo.get_text("TITLE_ID"), Some("CUSA12345"));
        assert_eq!(sfo.get_text("APP_VER"), Some("01.00"));
        assert_eq!(sfo.get("CATEGORY"), Some(&SfoValue::Integer(7)));
        assert_eq!(sfo.get_text("MISSING"), None);
    }

    #[test]
    fn build_round_trips_through_parse() {
        let entries = vec![
            ("TITLE_ID".to_owned(), SfoValue::Text("CUSA12345".into())),
            ("APP_VER".to_owned(), SfoValue::Text("01.00".into())),
            ("CATEGORY".to_owned(), SfoValue::Text("gd".into())),
            ("ATTRIBUTE".to_owned(), SfoValue::Integer(0)),
        ];
        let bytes = ParamSfo::build(&entries).unwrap();
        let parsed = ParamSfo::parse(&bytes).unwrap();
        assert_eq!(parsed.get_text("TITLE_ID"), Some("CUSA12345"));
        assert_eq!(parsed.get_text("APP_VER"), Some("01.00"));
        assert_eq!(parsed.get_text("CATEGORY"), Some("gd"));
        assert_eq!(parsed.get("ATTRIBUTE"), Some(&SfoValue::Integer(0)));
        // Keys come out sorted, whatever order they went in.
        let keys: Vec<&str> = parsed.entries.iter().map(|entry| entry.key.as_str()).collect();
        assert_eq!(keys, ["APP_VER", "ATTRIBUTE", "CATEGORY", "TITLE_ID"]);
        assert!(ParamSfo::build(&[]).is_err());
        let duplicate = vec![
            ("TITLE".to_owned(), SfoValue::Text("a".into())),
            ("TITLE".to_owned(), SfoValue::Text("b".into())),
        ];
        assert!(ParamSfo::build(&duplicate).is_err());
    }

    #[test]
    fn rejects_bad_magic_and_truncation() {
        assert!(ParamSfo::parse(b"nope").is_err());
        let mut bad = sample();
        bad[1] = b'X';
        assert!(ParamSfo::parse(&bad).is_err());
        assert!(ParamSfo::parse(&sample()[..30]).is_err());
    }
}
