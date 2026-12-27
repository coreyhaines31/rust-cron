//! Calendar arithmetic and reading and writing times.

use cron::Time;

fn read(input: &str) -> String {
    match cron::parse_time(input) {
        Ok(t) => t.to_string(),
        Err(e) => format!("error {}", e.code()),
    }
}

#[test]
fn leap_years_follow_the_gregorian_rules() {
    assert!(cron::is_leap_year(2024));
    assert!(cron::is_leap_year(2000));
    assert!(!cron::is_leap_year(1900));
    assert!(!cron::is_leap_year(2100));
    assert!(!cron::is_leap_year(2026));
    assert_eq!(cron::days_in_month(2024, 2), 29);
    assert_eq!(cron::days_in_month(2100, 2), 28);
    assert_eq!(cron::days_in_month(2026, 4), 30);
    assert_eq!(cron::days_in_month(2026, 12), 31);
}

#[test]
fn civil_day_numbers_round_trip_and_know_the_weekday() {
    assert_eq!(cron::days_from_civil(1970, 1, 1), 0);
    assert_eq!(cron::days_from_civil(2000, 3, 1), 11017);
    assert_eq!(cron::days_from_civil(1969, 12, 31), -1);
    assert_eq!(
        cron::civil_from_days(11017).to_string(),
        "2000-03-01T00:00:00"
    );
    assert_eq!(
        cron::civil_from_days(-719162).to_string(),
        "0001-01-01T00:00:00"
    );
    assert_eq!(
        cron::civil_from_days(cron::days_from_civil(9999, 12, 31)).to_string(),
        "9999-12-31T00:00:00"
    );
    // 2026-12-26 is a Saturday, 2024-02-29 a Thursday, 0001-01-01 a Monday.
    assert_eq!(cron::parse_time("2026-12-26").unwrap().weekday(), 6);
    assert_eq!(cron::parse_time("2024-02-29").unwrap().weekday(), 4);
    assert_eq!(cron::parse_time("0001-01-01").unwrap().weekday(), 1);
    for d in 0..1600i64 {
        let day = (d - 800) * 97;
        assert_eq!(cron::civil_from_days(day).days(), day);
    }
}

#[test]
fn reads_iso_times_without_offsets() {
    assert_eq!(read("2026-12-26T08:00:00"), "2026-12-26T08:00:00");
    assert_eq!(read("2026-12-26T08:00"), "2026-12-26T08:00:00");
    assert_eq!(read("2026-12-26 08:05:09"), "2026-12-26T08:05:09");
    assert_eq!(read("2026-12-26"), "2026-12-26T00:00:00");
    assert_eq!(read("2026-12-26T23:59:59Z"), "2026-12-26T23:59:59");
    assert_eq!(read("2026-12-26t23:59:59z"), "2026-12-26T23:59:59");
    assert_eq!(read(" 2024-02-29T12:00 "), "2024-02-29T12:00:00");
}

#[test]
fn refuses_malformed_and_impossible_times() {
    for input in [
        "",
        "2026-13-01",
        "2026-02-29",
        "2026-04-31",
        "2026-12-26T24:00",
        "2026-12-26T12:60",
        "2026-12-26T12:00:00+02:00",
        "2026-12-26T12:00:00.5",
        "2026/12/26",
        "26-12-2026",
        "0000-01-01",
        "2026-12-26T8:00",
        "10000-01-01",
        "2026-01-01x",
    ] {
        assert_eq!(read(input), "error bad_time", "{input:?}");
    }
    let message = |input: &str| cron::parse_time(input).unwrap_err().message();
    assert_eq!(
        message("2026-02-30"),
        "bad time \"2026-02-30\": the day must be from 1 to 28 in that month"
    );
    assert_eq!(
        message("0000-01-01"),
        "bad time \"0000-01-01\": the year must be from 1 to 9999"
    );
    assert_eq!(
        message("2026-01-01T00:00+01:00"),
        "bad time \"2026-01-01T00:00+01:00\": time zone offsets and fractional seconds are not supported; give UTC or local wall time as YYYY-MM-DDTHH:MM:SS"
    );
    assert_eq!(
        message("2026-1-01"),
        "bad time \"2026-1-01\": expected YYYY-MM-DD, YYYY-MM-DDTHH:MM or YYYY-MM-DDTHH:MM:SS"
    );
}

#[test]
fn unix_seconds_convert_both_ways_as_utc() {
    let t = cron::parse_time("2026-12-26T08:00:00").unwrap();
    assert_eq!(t.to_unix(), 1798272000);
    assert_eq!(
        Time::from_unix(1798272000).unwrap().to_string(),
        "2026-12-26T08:00:00"
    );
    assert_eq!(
        Time::from_unix(-1).unwrap().to_string(),
        "1969-12-31T23:59:59"
    );
    assert_eq!(
        Time::from_unix(0).unwrap().to_string(),
        "1970-01-01T00:00:00"
    );
    assert!(Time::from_unix(253402300800).is_err());
    assert_eq!(
        Time::from_unix(253402300799).unwrap().to_string(),
        "9999-12-31T23:59:59"
    );
    assert_eq!(
        Time::from_unix(-62135596800).unwrap().to_string(),
        "0001-01-01T00:00:00"
    );
    assert!(Time::from_unix(-62135596801).is_err());
}

#[test]
fn new_checks_every_part_and_times_compare_in_order() {
    assert!(Time::new(2026, 2, 29, 0, 0, 0).is_err());
    assert!(Time::new(2024, 2, 29, 23, 59, 59).is_ok());
    assert!(Time::new(2026, 1, 1, 24, 0, 0).is_err());
    assert!(Time::new(0, 1, 1, 0, 0, 0).is_err());
    let a = Time::new(2026, 12, 31, 23, 59, 59).unwrap();
    let b = Time::new(2027, 1, 1, 0, 0, 0).unwrap();
    assert!(a < b);
}
