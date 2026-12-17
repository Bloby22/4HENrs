//! UTC timestamps for file names, from Unix seconds.

/// Format Unix `seconds` as `YYYYMMDD-HHMMSS` in UTC.
///
/// Uses the civil-from-days algorithm; valid for any date from 1970 on.
#[must_use]
#[allow(clippy::cast_sign_loss)]
pub fn file_stamp(unix_seconds: i64) -> String {
    let days = unix_seconds.div_euclid(86_400);
    let secs_of_day = unix_seconds.rem_euclid(86_400);
    let (hour, minute, second) = (secs_of_day / 3600, (secs_of_day % 3600) / 60, secs_of_day % 60);
    // Howard Hinnant's civil_from_days, shifted to the Unix epoch.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 { month_prime + 3 } else { month_prime - 9 };
    if month <= 2 {
        year += 1;
    }
    format!("{year:04}{month:02}{day:02}-{hour:02}{minute:02}{second:02}")
}

#[cfg(test)]
mod tests {
    use super::file_stamp;

    #[test]
    fn formats_known_timestamps() {
        assert_eq!(file_stamp(0), "19700101-000000");
        // 2026-12-17 20:30:00 UTC.
        assert_eq!(file_stamp(1_797_539_400), "20261217-203000");
        // Leap day: 2024-02-29 12:00:00 UTC.
        assert_eq!(file_stamp(1_709_208_000), "20240229-120000");
    }
}
