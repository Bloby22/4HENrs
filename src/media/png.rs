//! Minimal PNG header inspection for screenshots.
//!
//! Only the signature and `IHDR` chunk are read (dimensions, bit depth,
//! colour type) and the chunk CRC is verified. Pixel data is never decoded.

use crate::core::checksum::crc32;
use crate::core::error::{Error, Result};

const SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// Facts from a PNG `IHDR` chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PngInfo {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Bits per channel.
    pub bit_depth: u8,
    /// PNG colour type byte (2 = RGB, 6 = RGBA, ...).
    pub color_type: u8,
}

impl PngInfo {
    /// True for the colour types that carry an alpha channel.
    #[must_use]
    pub fn has_alpha(&self) -> bool {
        matches!(self.color_type, 4 | 6)
    }

    /// Total pixel count.
    #[must_use]
    pub fn pixels(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}

/// Inspect the header of PNG `data` (at least the first 33 bytes).
pub fn inspect_png(data: &[u8]) -> Result<PngInfo> {
    if data.len() < 33 {
        return Err(Error::Truncated { needed: 33, got: data.len() });
    }
    if data[..8] != SIGNATURE {
        return Err(Error::InvalidFormat("missing PNG signature".to_owned()));
    }
    let chunk_len = u32::from_be_bytes([data[8], data[9], data[10], data[11]]);
    if chunk_len != 13 || &data[12..16] != b"IHDR" {
        return Err(Error::InvalidFormat("first chunk is not IHDR".to_owned()));
    }
    let stored_crc = u32::from_be_bytes([data[29], data[30], data[31], data[32]]);
    if crc32(&data[12..29]) != stored_crc {
        return Err(Error::InvalidFormat("IHDR CRC mismatch".to_owned()));
    }
    let width = u32::from_be_bytes([data[16], data[17], data[18], data[19]]);
    let height = u32::from_be_bytes([data[20], data[21], data[22], data[23]]);
    if width == 0 || height == 0 {
        return Err(Error::InvalidFormat("PNG dimensions must be non-zero".to_owned()));
    }
    Ok(PngInfo { width, height, bit_depth: data[24], color_type: data[25] })
}

#[cfg(test)]
mod tests {
    use super::inspect_png;
    use crate::core::checksum::crc32;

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
}
