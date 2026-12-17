//! Tests for `ps4rs::media::png`, moved out of `src/`.

use ps4rs::core::checksum::crc32;
use ps4rs::media::png::inspect_png;

fn sample_png() -> Vec<u8> {
    let mut data = vec![137, 80, 78, 71, 13, 10, 26, 10];
    data.extend_from_slice(&13_u32.to_be_bytes());
    let mut ihdr = b"IHDR".to_vec();
    ihdr.extend_from_slice(&1920_u32.to_be_bytes());
    ihdr.extend_from_slice(&1080_u32.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    let crc = crc32(&ihdr);
    data.extend_from_slice(&ihdr);
    data.extend_from_slice(&crc.to_be_bytes());
    data
}

#[test]
fn reads_ihdr() {
    let info = inspect_png(&sample_png()).unwrap();
    assert_eq!(info.width, 1920);
    assert_eq!(info.height, 1080);
    assert!(info.has_alpha());
    assert_eq!(info.pixels(), 1920 * 1080);
}

#[test]
fn rejects_garbage() {
    assert!(inspect_png(b"not a png at all, honestly......").is_err());
    assert!(inspect_png(&[137, 80]).is_err());
    let mut broken = sample_png();
    broken[20] ^= 0xFF;
    assert!(inspect_png(&broken).is_err());
}
