//! Finding run times. Expected times come from a separate brute-force reference, not from
//! this code.

use cron::Time;

/// The next `count` runs after `from`, comma-separated.
fn next(expr: &str, from: &str, count: usize) -> String {
    let s = cron::parse(expr).unwrap();
    let shown: Vec<String> = s
        .next_runs(cron::parse_time(from).unwrap(), count)
        .iter()
        .map(Time::to_string)
        .collect();
    shown.join(",")
}

fn previous(expr: &str, before: &str) -> String {
    match cron::parse(expr)
        .unwrap()
        .previous_before(cron::parse_time(before).unwrap())
    {
        Some(t) => t.to_string(),
        None => "none".to_string(),
    }
}

#[test]
fn steps_and_ranges_on_weekdays() {
    assert_eq!(
        next("*/15 9-17 * * MON-FRI", "2026-12-26T08:00:00", 5),
        "2026-12-28T09:00:00,2026-12-28T09:15:00,2026-12-28T09:30:00,2026-12-28T09:45:00,2026-12-28T10:00:00"
    );
    assert_eq!(
        previous("*/15 9-17 * * MON-FRI", "2026-12-28T09:00:00"),
        "2026-12-25T17:45:00"
    );
}

#[test]
fn runs_are_strictly_after_the_start() {
    assert_eq!(
        next("0 9 * * *", "2026-12-26T09:00:00", 1),
        "2026-12-27T09:00:00"
    );
    assert_eq!(
        next("0 9 * * *", "2026-12-26T08:59:59", 1),
        "2026-12-26T09:00:00"
    );
    assert_eq!(
        next("* * * * *", "2026-12-26T08:00:30", 2),
        "2026-12-26T08:01:00,2026-12-26T08:02:00"
    );
    assert_eq!(
        previous("0 0 * * *", "2026-12-26T00:00:00"),
        "2026-12-25T00:00:00"
    );
    assert_eq!(
        previous("0 0 * * *", "2026-12-26T00:00:01"),
        "2026-12-26T00:00:00"
    );
}

#[test]
fn month_and_year_rollover() {
    assert_eq!(
        next("0 0 1 * *", "2026-01-31T12:00:00", 3),
        "2026-02-01T00:00:00,2026-03-01T00:00:00,2026-04-01T00:00:00"
    );
    assert_eq!(
        next("0 0 1 1 *", "2026-06-01T00:00:00", 2),
        "2027-01-01T00:00:00,2028-01-01T00:00:00"
    );
    assert_eq!(
        next("59 23 31 12 *", "2026-12-31T23:59:00", 1),
        "2027-12-31T23:59:00"
    );
    assert_eq!(
        next("0 0 * * *", "2026-12-31T23:59:59", 1),
        "2027-01-01T00:00:00"
    );
    assert_eq!(
        next("0 0 31 * *", "2026-01-31T00:00:00", 3),
        "2026-03-31T00:00:00,2026-05-31T00:00:00,2026-07-31T00:00:00"
    );
    assert_eq!(
        next("0 12 * JAN-MAR SAT,SUN", "2026-12-26T08:00:00", 3),
        "2027-01-02T12:00:00,2027-01-03T12:00:00,2027-01-09T12:00:00"
    );
    assert_eq!(
        previous("0 0 1 1 *", "2026-01-01T00:00:00"),
        "2025-01-01T00:00:00"
    );
}

#[test]
fn leap_days() {
    assert_eq!(
        next("0 0 29 2 *", "2026-01-01T00:00:00", 3),
        "2028-02-29T00:00:00,2032-02-29T00:00:00,2036-02-29T00:00:00"
    );
    // 2100 is not a leap year.
    assert_eq!(
        next("0 0 29 2 *", "2096-03-01T00:00:00", 1),
        "2104-02-29T00:00:00"
    );
    assert_eq!(
        previous("0 0 29 2 *", "2026-01-01T00:00:00"),
        "2024-02-29T00:00:00"
    );
    assert_eq!(
        next("0 0 * 2 *", "2024-02-28T00:00:00", 2),
        "2024-02-29T00:00:00,2025-02-01T00:00:00"
    );
}

#[test]
fn day_of_month_or_day_of_week_when_both_are_restricted() {
    // The 13th or any Friday.
    assert_eq!(
        next("0 0 13 * FRI", "2026-02-01T00:00:00", 6),
        "2026-02-06T00:00:00,2026-02-13T00:00:00,2026-02-20T00:00:00,2026-02-27T00:00:00,2026-03-06T00:00:00,2026-03-13T00:00:00"
    );
    assert_eq!(
        next("30 4 1,15 * 5", "2026-12-26T08:00:00", 5),
        "2027-01-01T04:30:00,2027-01-08T04:30:00,2027-01-15T04:30:00,2027-01-22T04:30:00,2027-01-29T04:30:00"
    );
    // Only one restricted: the other is ignored.
    assert_eq!(
        next("0 0 13 * *", "2026-02-01T00:00:00", 2),
        "2026-02-13T00:00:00,2026-03-13T00:00:00"
    );
    assert_eq!(
        next("0 0 * * FRI", "2026-02-01T00:00:00", 2),
        "2026-02-06T00:00:00,2026-02-13T00:00:00"
    );
    // A day field starting with * counts as unrestricted, so both must match: odd days that
    // are Mondays.
    assert_eq!(
        next("0 0 */2 * MON", "2026-01-01T00:00:00", 4),
        "2026-01-05T00:00:00,2026-01-19T00:00:00,2026-02-09T00:00:00,2026-02-23T00:00:00"
    );
    let s = cron::parse("0 0 13 * FRI").unwrap();
    assert!(s.day_matches(2, 13, 5));
    assert!(s.day_matches(2, 6, 5));
    assert!(s.day_matches(2, 13, 2));
    assert!(!s.day_matches(2, 14, 6));
}

#[test]
fn sunday_is_0_or_7_and_weekly_runs_on_sunday() {
    assert_eq!(
        next("0 9 * * 7", "2026-12-26T08:00:00", 1),
        "2026-12-27T09:00:00"
    );
    assert_eq!(
        next("@weekly", "2026-12-26T08:00:00", 1),
        "2026-12-27T00:00:00"
    );
}

#[test]
fn seconds_field() {
    assert_eq!(
        next("*/20 * * * * *", "2026-12-26T08:00:59", 2),
        "2026-12-26T08:01:00,2026-12-26T08:01:20"
    );
    assert_eq!(
        previous("15 0 9 * * *", "2026-12-26T09:00:15"),
        "2026-12-25T09:00:15"
    );
}

#[test]
fn impossible_dates_return_no_runs_within_the_bounded_search() {
    assert_eq!(next("0 0 30 2 *", "2026-01-01T00:00:00", 5), "");
    assert_eq!(next("0 0 31 4,6,9,11 *", "2026-01-01T00:00:00", 1), "");
    assert_eq!(previous("0 0 30 2 *", "2026-01-01T00:00:00"), "none");
    assert!(!cron::parse("0 0 30 2 *").unwrap().is_possible());
    assert!(!cron::parse("0 0 31 FEB *").unwrap().is_possible());
    assert!(cron::parse("0 0 29 2 *").unwrap().is_possible());
    // Either-match makes February 30 reachable through the weekday.
    assert_eq!(
        next("0 0 30 2 MON", "2026-01-01T00:00:00", 1),
        "2026-02-02T00:00:00"
    );
}

#[test]
fn the_search_stops_at_the_ends_of_the_calendar() {
    assert_eq!(
        next("* * * * *", "9999-12-31T23:58:00", 5),
        "9999-12-31T23:59:00"
    );
    assert_eq!(previous("* * * * *", "0001-01-01T00:00:00"), "none");
    assert_eq!(
        previous("* * * * *", "0001-01-01T00:01:00"),
        "0001-01-01T00:00:00"
    );
    assert_eq!(next("0 0 1 1 *", "9999-06-01T00:00:00", 1), "");
}

#[test]
fn previous_runs_walk_back_latest_first() {
    let s = cron::parse("0 0 1 * *").unwrap();
    let from = cron::parse_time("2026-12-26T08:00:00").unwrap();
    let shown: Vec<String> = s
        .previous_runs(from, 2)
        .iter()
        .map(Time::to_string)
        .collect();
    assert_eq!(shown, ["2026-12-01T00:00:00", "2026-11-01T00:00:00"]);
    let s = cron::parse("* * * * *").unwrap();
    let from = cron::parse_time("0001-01-01T00:02:00").unwrap();
    assert_eq!(s.previous_runs(from, 5).len(), 2);
}

#[test]
fn matches_checks_every_field() {
    let s = cron::parse("0 9 * * MON").unwrap();
    assert!(s.matches(cron::parse_time("2026-12-28T09:00:00").unwrap()));
    assert!(!s.matches(cron::parse_time("2026-12-28T09:00:30").unwrap()));
    assert!(!s.matches(cron::parse_time("2026-12-29T09:00:00").unwrap()));
}

#[test]
fn next_and_previous_agree_with_a_minute_by_minute_scan() {
    let exprs = [
        "*/7 */5 * * *",
        "0 0 13 * FRI",
        "15 10 */3 * 1-3",
        "0,30 8-9 1-7 * MON",
        "5 4 * 2 SUN",
        "0 0 L * *",
    ];
    for e in exprs {
        let Ok(s) = cron::parse(e) else {
            assert_eq!(e, "0 0 L * *");
            continue;
        };
        let start = cron::parse_time("2027-12-20T00:00:00").unwrap().to_unix();
        let found: Vec<i64> = (0..60 * 24 * 80)
            .map(|i| Time::from_unix(start + i * 60).unwrap())
            .filter(|&t| s.matches(t))
            .map(|t| t.to_unix())
            .collect();
        assert!(found.len() > 2, "{e}");
        let mut from = Time::from_unix(start - 1).unwrap();
        for &f in &found {
            let n = s.next_after(from).unwrap();
            assert_eq!(n.to_unix(), f, "{e}");
            from = n;
        }
        // Walking back from the last match reaches each earlier match in turn.
        let mut back = from;
        for &f in found[..found.len() - 1].iter().rev() {
            let p = s.previous_before(back).unwrap();
            assert_eq!(p.to_unix(), f, "{e}");
            back = p;
        }
    }
}
