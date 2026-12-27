//! English descriptions.

fn said(input: &str) -> String {
    match cron::parse(input) {
        Ok(s) => s.describe(),
        Err(e) => format!("error {}", e.code()),
    }
}

fn check(cases: &[(&str, &str)]) {
    for (input, want) in cases {
        assert_eq!(said(input), *want, "{input}");
    }
}

#[test]
fn fixed_times_and_weekdays() {
    check(&[
        ("0 9 * * MON", "At 09:00 on Monday"),
        (
            "30 17 * * 1,3,5",
            "At 17:30 on Monday, Wednesday and Friday",
        ),
        ("0 9,17 * * *", "At 09:00 and 17:00"),
        ("15 0 9 * * *", "At 09:00:15"),
        ("0 22 * * 1-5", "At 22:00, Monday through Friday"),
        ("0 9 * * 7", "At 09:00 on Sunday"),
    ]);
}

#[test]
fn shortcuts() {
    check(&[
        ("@yearly", "At 00:00 on January 1"),
        ("@monthly", "At 00:00 on day 1 of the month"),
        ("@weekly", "At 00:00 on Sunday"),
        ("@daily", "At 00:00"),
        ("@midnight", "At 00:00"),
        ("@hourly", "Every hour"),
    ]);
}

#[test]
fn repeating_times() {
    check(&[
        ("* * * * *", "Every minute"),
        (
            "*/15 9-17 * * MON-FRI",
            "Every 15 minutes, between 09:00 and 17:59, Monday through Friday",
        ),
        ("5 * * * *", "At 5 minutes past the hour"),
        ("1 */2 * * *", "At 1 minute past the hour, every 2 hours"),
        ("0 */6 * * *", "Every 6 hours"),
        ("*/10 9 * * *", "Every 10 minutes, between 09:00 and 09:59"),
        (
            "30 9-17 * * *",
            "At 30 minutes past the hour, between 09:00 and 17:59",
        ),
        ("0-10 * * * *", "Every minute from 0 through 10"),
        (
            "0,30 8,12 * * *",
            "At minutes 0 and 30, during hours 08 and 12",
        ),
        ("*/20 * * * * *", "Every 20 seconds"),
        ("10 * * * * *", "At 10 seconds past the minute"),
        ("0,30 */5 * * * *", "At seconds 0 and 30, every 5 minutes"),
    ]);
}

#[test]
fn unusual_mixes_fall_back_to_the_field_text() {
    check(&[
        ("1-5,*/20 * * * *", "At minutes 1-5,*/20"),
        (
            "0 1-5/2 * * *",
            "At 0 minutes past the hour, every 2 hours from 1 through 5",
        ),
        ("0 0 1-5,10 * *", "At 00:00 on days 1-5,10 of the month"),
        (
            "0 0 5-20/5 * *",
            "At 00:00 on every 5th day from day 5 through 20 of the month",
        ),
    ]);
}

#[test]
fn days_of_the_month_and_months() {
    check(&[
        ("0 0 1,15 * *", "At 00:00 on days 1 and 15 of the month"),
        ("0 0 1-7 * *", "At 00:00 on days 1 through 7 of the month"),
        ("0 0 */2 * *", "At 00:00 on every 2nd day of the month"),
        (
            "0 0 1 */3 *",
            "At 00:00 on day 1 of the month in every 3rd month",
        ),
        ("0 12 * JAN-MAR *", "At 12:00, January through March"),
        (
            "0 12 * 1,7 SAT,SUN",
            "At 12:00 on Saturday and Sunday in January and July",
        ),
    ]);
}

#[test]
fn both_day_fields_restricted_read_as_either() {
    check(&[
        (
            "0 0 13 * FRI",
            "At 00:00 on day 13 of the month or on Friday",
        ),
        (
            "0 0 */2 * MON",
            "At 00:00 on every 2nd day of the month if it is Monday",
        ),
    ]);
}

#[test]
fn impossible_dates_say_they_never_run() {
    check(&[(
        "0 0 30 2 *",
        "At 00:00 on February 30 (never runs: no such date)",
    )]);
}
