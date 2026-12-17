//! Tests for `ps4rs::formats::param_sfo`, moved out of `src/`.

use ps4rs::formats::param_sfo::{ParamSfo, SfoValue, MAGIC};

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
