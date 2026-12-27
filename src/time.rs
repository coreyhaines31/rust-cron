use std::fmt;

use crate::Error;

/// A wall-clock time to the second, with no time zone: read it as UTC or as naive local time.
/// Times compare in field order, so `a < b` means `a` is earlier. Years run from 1 to 9999 on
/// the proleptic Gregorian calendar. `Display` writes ISO 8601 without an offset, such as
/// `2026-12-26T09:00:00`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time {
    pub year: u64,
    pub month: u64,
    pub day: u64,
    pub hour: u64,
    pub minute: u64,
    pub second: u64,
}

/// The first year a `Time` can hold.
pub const MIN_YEAR: u64 = 1;
/// The last year a `Time` can hold.
pub const MAX_YEAR: u64 = 9999;

/// Whether `year` has a February 29 (Gregorian rules).
pub fn is_leap_year(year: u64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// The number of days in `month` (1 to 12) of `year`.
pub fn days_in_month(year: u64, month: u64) -> u64 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days since 1970-01-01 for a valid civil date (Howard Hinnant's algorithm).
pub fn days_from_civil(year: u64, month: u64, day: u64) -> i64 {
    let y = year as i64 - i64::from(month <= 2);
    let era = if y >= 0 { y / 400 } else { (y - 399) / 400 };
    let yoe = y - era * 400;
    let m = month as i64;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// The civil date `days` after 1970-01-01, at midnight.
pub fn civil_from_days(days: i64) -> Time {
    let z = days + 719468;
    let era = if z >= 0 {
        z / 146097
    } else {
        (z - 146096) / 146097
    };
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    Time {
        year: y as u64,
        month: m as u64,
        day: d as u64,
        hour: 0,
        minute: 0,
        second: 0,
    }
}

/// The day of the week for a days-since-1970 count: 0 is Sunday, 6 is Saturday.
pub fn weekday_of_days(days: i64) -> u64 {
    // 1970-01-01 was a Thursday (4).
    ((days % 7 + 7 + 4) % 7) as u64
}

impl Time {
    /// Builds a time, or fails when a part is out of range (such as February 30 or hour 24).
    pub fn new(
        year: u64,
        month: u64,
        day: u64,
        hour: u64,
        minute: u64,
        second: u64,
    ) -> Result<Time, Error> {
        let refuse = |reason: String| Error::BadTime {
            input: format!("{year}-{month}-{day} {hour}:{minute}:{second}"),
            reason,
        };
        if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
            return Err(refuse(format!(
                "the year must be from {MIN_YEAR} to {MAX_YEAR}"
            )));
        }
        if !(1..=12).contains(&month) {
            return Err(refuse("the month must be from 1 to 12".into()));
        }
        let last_day = days_in_month(year, month);
        if day < 1 || day > last_day {
            return Err(refuse(format!(
                "the day must be from 1 to {last_day} in that month"
            )));
        }
        if hour > 23 || minute > 59 || second > 59 {
            return Err(refuse(
                "the time of day must be from 00:00:00 to 23:59:59".into(),
            ));
        }
        Ok(Time {
            year,
            month,
            day,
            hour,
            minute,
            second,
        })
    }

    /// Days since 1970-01-01 for the date part.
    pub fn days(&self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
    }

    /// The day of the week: 0 is Sunday, 6 is Saturday.
    pub fn weekday(&self) -> u64 {
        weekday_of_days(self.days())
    }

    /// Seconds since midnight.
    pub fn second_of_day(&self) -> u64 {
        self.hour * 3600 + self.minute * 60 + self.second
    }

    /// Seconds since 1970-01-01T00:00:00, reading the time as UTC.
    pub fn to_unix(&self) -> i64 {
        self.days() * 86400 + self.second_of_day() as i64
    }

    /// The UTC time `seconds` after 1970-01-01T00:00:00 (negative for earlier), or fails
    /// outside the years 1 to 9999.
    pub fn from_unix(seconds: i64) -> Result<Time, Error> {
        let lo = days_from_civil(MIN_YEAR, 1, 1) * 86400;
        let hi = days_from_civil(MAX_YEAR, 12, 31) * 86400 + 86399;
        if seconds < lo || seconds > hi {
            return Err(Error::BadTime {
                input: seconds.to_string(),
                reason: format!("it is outside the years {MIN_YEAR} to {MAX_YEAR}"),
            });
        }
        let days = seconds.div_euclid(86400);
        Ok(at_second(days, seconds.rem_euclid(86400) as u64))
    }
}

/// The time `second_of_day` seconds after midnight on day `days` (since 1970-01-01).
pub(crate) fn at_second(days: i64, second_of_day: u64) -> Time {
    Time {
        hour: second_of_day / 3600,
        minute: second_of_day / 60 % 60,
        second: second_of_day % 60,
        ..civil_from_days(days)
    }
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

/// Reads exactly `width` ASCII digits of `s` starting at `at`.
fn digits_at(s: &[u8], at: usize, width: usize) -> Option<u64> {
    let digits = s.get(at..at + width)?;
    digits.iter().try_fold(0, |n, &c| {
        c.is_ascii_digit().then(|| n * 10 + u64::from(c - b'0'))
    })
}

const SHAPE: &str = "expected YYYY-MM-DD, YYYY-MM-DDTHH:MM or YYYY-MM-DDTHH:MM:SS";
const NO_OFFSETS: &str = "time zone offsets and fractional seconds are not supported; give UTC or local wall time as YYYY-MM-DDTHH:MM:SS";

/// Reads `YYYY-MM-DD`, `YYYY-MM-DDTHH:MM` or `YYYY-MM-DDTHH:MM:SS`. A space works in place of
/// `T`, and a trailing `Z` is allowed (the time is read as UTC either way). Numeric offsets
/// such as `+02:00` and fractional seconds are refused, since v1 has no time zones.
pub fn parse_time(input: &str) -> Result<Time, Error> {
    let refuse = |reason: &str| Error::BadTime {
        input: input.to_string(),
        reason: reason.to_string(),
    };
    let trimmed = input.trim_ascii();
    let s = trimmed
        .strip_suffix(['Z', 'z'])
        .unwrap_or(trimmed)
        .as_bytes();
    let (Some(year), Some(month), Some(day)) =
        (digits_at(s, 0, 4), digits_at(s, 5, 2), digits_at(s, 8, 2))
    else {
        return Err(refuse(SHAPE));
    };
    if s[4] != b'-' || s[7] != b'-' {
        return Err(refuse(SHAPE));
    }
    let (mut hour, mut minute, mut second) = (0, 0, 0);
    if s.len() > 10 {
        if !matches!(s[10], b'T' | b't' | b' ') {
            return Err(refuse(SHAPE));
        }
        let (Some(h), Some(m)) = (digits_at(s, 11, 2), digits_at(s, 14, 2)) else {
            return Err(refuse(SHAPE));
        };
        if s[13] != b':' {
            return Err(refuse(SHAPE));
        }
        hour = h;
        minute = m;
        if s.len() > 16 {
            if s[16] != b':' {
                return Err(refuse(NO_OFFSETS));
            }
            second = digits_at(s, 17, 2).ok_or_else(|| refuse(SHAPE))?;
            if s.len() > 19 {
                return Err(refuse(NO_OFFSETS));
            }
        }
    }
    Time::new(year, month, day, hour, minute, second).map_err(|e| match e {
        Error::BadTime { reason, .. } => refuse(&reason),
        other => other,
    })
}
