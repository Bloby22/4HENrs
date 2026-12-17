//! Human durations such as `1h 02m 03s`, `90m` or `45s`.

use crate::core::error::{Error, Result};

/// Format seconds as `1h 02m 03s` (hours omitted when zero).
#[must_use]
pub fn format_duration(total_seconds: u64) -> String {
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;
    if hours > 0 {
        format!("{hours}h {minutes:02}m {seconds:02}s")
    } else if minutes > 0 {
        format!("{minutes}m {seconds:02}s")
    } else {
        format!("{seconds}s")
    }
}

/// Parse `1h30m`, `90m`, `45s` or a bare number of seconds.
pub fn parse_duration(raw: &str) -> Result<u64> {
    let text = raw.trim().to_ascii_lowercase().replace(' ', "");
    if text.is_empty() {
        return Err(Error::InvalidFormat("duration must not be empty".to_owned()));
    }
    if let Ok(seconds) = text.parse::<u64>() {
        return Ok(seconds);
    }
    let mut total: u64 = 0;
    let mut number = String::new();
    for c in text.chars() {
        if c.is_ascii_digit() {
            number.push(c);
            continue;
        }
        let value: u64 =
            number.parse().map_err(|_| Error::InvalidFormat(format!("bad duration {raw:?}")))?;
        number.clear();
        let multiplier = match c {
            'h' => 3600,
            'm' => 60,
            's' => 1,
            _ => return Err(Error::InvalidFormat(format!("bad duration unit {c:?}"))),
        };
        total = total
            .checked_add(value * multiplier)
            .ok_or_else(|| Error::InvalidFormat("duration overflow".to_owned()))?;
    }
    if !number.is_empty() {
        return Err(Error::InvalidFormat(format!("duration {raw:?} is missing a unit")));
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::{format_duration, parse_duration};

    #[test]
    fn formats_durations() {
        assert_eq!(format_duration(45), "45s");
        assert_eq!(format_duration(125), "2m 05s");
        assert_eq!(format_duration(3723), "1h 02m 03s");
    }

    #[test]
    fn parses_durations() {
        assert_eq!(parse_duration("90").unwrap(), 90);
        assert_eq!(parse_duration("1h30m").unwrap(), 5400);
        assert_eq!(parse_duration("2m 05s").unwrap(), 125);
        for bad in ["", "1x", "h", "10m5"] {
            assert!(parse_duration(bad).is_err(), "{bad}");
        }
    }
}
