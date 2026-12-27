//! Parsing: fields, steps, ranges, names, shortcuts and refusals.

/// The values field `index` allows (0 seconds ... 5 day of week), comma-separated, or the
/// error code.
fn values(input: &str, index: usize) -> String {
    match cron::parse(input) {
        Ok(s) => {
            let f = match index {
                0 => &s.second,
                1 => &s.minute,
                2 => &s.hour,
                3 => &s.day_of_month,
                4 => &s.month,
                _ => &s.day_of_week,
            };
            let shown: Vec<String> = f.values().iter().map(u64::to_string).collect();
            shown.join(",")
        }
        Err(e) => format!("error {}", e.code()),
    }
}

/// The error as `code/field: message`, or `"ok"`.
fn refusal(input: &str) -> String {
    match cron::parse(input) {
        Ok(_) => "ok".to_string(),
        Err(e) => format!("{}/{}: {}", e.code(), e.field(), e.message()),
    }
}

fn expanded(input: &str) -> String {
    match cron::parse(input) {
        Ok(s) => s.fields,
        Err(e) => format!("error {}", e.code()),
    }
}

#[test]
fn steps() {
    assert_eq!(values("*/15 * * * *", 1), "0,15,30,45");
    assert_eq!(values("1-10/2 * * * *", 1), "1,3,5,7,9");
    assert_eq!(values("5/20 * * * *", 1), "5,25,45");
    assert_eq!(values("0 */7 * * *", 2), "0,7,14,21");
    assert_eq!(values("0 0 */10 * *", 3), "1,11,21,31");
    assert_eq!(values("0 0 * */4 *", 4), "1,5,9");
    assert_eq!(values("0 0 * * */2", 5), "0,2,4,6");
    assert_eq!(values("*/60 * * * *", 1), "0");
}

#[test]
fn ranges_and_lists() {
    assert_eq!(values("1,2,3 * * * *", 1), "1,2,3");
    assert_eq!(values("1-3,10-12 * * * *", 1), "1,2,3,10,11,12");
    assert_eq!(values("0 22,2,9-10 * * *", 2), "2,9,10,22");
    assert_eq!(values("0 0 15,1 * *", 3), "1,15");
    assert_eq!(values("59 23 31 12 *", 1), "59");
    assert_eq!(values("0 0 1-3,2-4 * *", 3), "1,2,3,4");
}

#[test]
fn month_and_day_names_any_case_and_7_as_sunday() {
    assert_eq!(values("0 0 1 JAN-MAR *", 4), "1,2,3");
    assert_eq!(values("0 0 1 jan,Jul,DEC *", 4), "1,7,12");
    assert_eq!(values("0 9 * * MON-FRI", 5), "1,2,3,4,5");
    assert_eq!(values("0 9 * * sun", 5), "0");
    assert_eq!(values("0 9 * * 7", 5), "0");
    assert_eq!(values("0 9 * * 5-7", 5), "0,5,6");
    assert_eq!(values("0 9 * * SAT,SUN", 5), "0,6");
    assert_eq!(values("0 9 * * 1-7", 5), "0,1,2,3,4,5,6");
    assert_eq!(values("0 0 1 FEB-4 *", 4), "2,3,4");
}

#[test]
fn shortcuts_expand_to_five_fields() {
    assert_eq!(expanded("@yearly"), "0 0 1 1 *");
    assert_eq!(expanded("@annually"), "0 0 1 1 *");
    assert_eq!(expanded("@monthly"), "0 0 1 * *");
    assert_eq!(expanded("@weekly"), "0 0 * * 0");
    assert_eq!(expanded("@daily"), "0 0 * * *");
    assert_eq!(expanded("@MIDNIGHT"), "0 0 * * *");
    assert_eq!(expanded(" @hourly "), "0 * * * *");
    let s = cron::parse("@daily").unwrap();
    assert_eq!(s.source, "@daily");
    assert!(!s.has_seconds);
    assert_eq!(cron::shortcut(" @Weekly "), Some("0 0 * * 0"));
    assert_eq!(cron::shortcut("@reboot"), None);
    assert_eq!(cron::shortcut("0 0 * * *"), None);
}

#[test]
fn six_fields_put_seconds_first() {
    let s = cron::parse("30 */20 * * * *").unwrap();
    assert!(s.has_seconds);
    assert_eq!(values("30 */20 * * * *", 0), "30");
    assert_eq!(values("30 */20 * * * *", 1), "0,20,40");
    assert_eq!(values("*/20 * * * *", 0), "0");
    assert!(!cron::parse("*/20 * * * *").unwrap().has_seconds);
}

#[test]
fn extra_spaces_and_tabs_separate_fields() {
    assert_eq!(expanded("  0  9 * *\tMON "), "0 9 * * MON");
    assert_eq!(cron::parse("\t0 0 * * *\r").unwrap().source, "0 0 * * *");
}

#[test]
fn a_field_starting_with_star_counts_as_unrestricted() {
    let s = cron::parse("0 0 */2 * MON").unwrap();
    assert!(s.day_of_month.star);
    assert!(!s.day_of_week.star);
    assert!(!cron::parse("0 0 1-31 * *").unwrap().day_of_month.star);
}

#[test]
fn wrong_field_counts_and_shortcuts_are_refused() {
    assert_eq!(
        refusal(""),
        "empty/: empty expression: give 5 fields (minute hour day-of-month month day-of-week) or a shortcut such as @daily"
    );
    assert_eq!(refusal("   "), refusal(""));
    assert!(refusal("* * * *").starts_with("field_count/: \"* * * *\" has 4 fields; expected 5"));
    assert!(refusal("* * * * * * *").starts_with("field_count/: \"* * * * * * *\" has 7 fields"));
    assert!(refusal("*").starts_with("field_count/: \"*\" has 1 field;"));
    assert_eq!(
        refusal("@reboot"),
        "unknown_shortcut/: unknown shortcut \"@reboot\": @reboot runs at startup and has no run times"
    );
    assert!(refusal("@often")
        .starts_with("unknown_shortcut/: unknown shortcut \"@often\": use @yearly"));
    assert!(refusal("@daily\t0").starts_with("unknown_shortcut/: unknown shortcut \"@daily 0\""));
}

#[test]
fn out_of_range_values_name_the_field() {
    let cases = [
        ("60 * * * *", "bad_field/minute: bad minute field \"60\": 60 is out of range 0-59"),
        ("* 24 * * *", "bad_field/hour: bad hour field \"24\": 24 is out of range 0-23"),
        ("* * 0 * *", "bad_field/day of month: bad day of month field \"0\": 0 is out of range 1-31"),
        ("* * 32 * *", "bad_field/day of month: bad day of month field \"32\": 32 is out of range 1-31"),
        ("* * * 13 *", "bad_field/month: bad month field \"13\": 13 is out of range 1-12"),
        ("* * * 0 *", "bad_field/month: bad month field \"0\": 0 is out of range 1-12"),
        ("* * * * 8", "bad_field/day of week: bad day of week field \"8\": 8 is out of range 0-7"),
        ("60 * * * * *", "bad_field/second: bad second field \"60\": 60 is out of range 0-59"),
        (
            "1,2,99999999999999999999 * * * *",
            "bad_field/minute: bad minute field \"1,2,99999999999999999999\": 99999999999999999999 is out of range 0-59",
        ),
    ];
    for (input, want) in cases {
        assert_eq!(refusal(input), want, "{input}");
    }
}

#[test]
fn malformed_values_ranges_and_steps_are_refused() {
    let cases = [
        ("* * * FOO *", "bad_field/month: bad month field \"FOO\": \"FOO\" is not a number from 1 to 12 or a name JAN-DEC"),
        ("* * * * MONDAY", "bad_field/day of week: bad day of week field \"MONDAY\": \"MONDAY\" is not a number from 0 to 7 or a name SUN-SAT"),
        ("a * * * *", "bad_field/minute: bad minute field \"a\": \"a\" is not a number from 0 to 59"),
        ("* * MON * *", "bad_field/day of month: bad day of month field \"MON\": \"MON\" is not a number from 1 to 31"),
        ("* * * * MON-SUN", "bad_field/day of week: bad day of week field \"MON-SUN\": the range MON-SUN ends before it starts"),
        ("30-10 * * * *", "bad_field/minute: bad minute field \"30-10\": the range 30-10 ends before it starts"),
        ("*/0 * * * *", "bad_field/minute: bad minute field \"*/0\": a step of 0 is not allowed"),
        ("*/61 * * * *", "bad_field/minute: bad minute field \"*/61\": the step 61 is larger than the field's 60 values"),
        ("* */x * * *", "bad_field/hour: bad hour field \"*/x\": the step after / must be a whole number"),
        ("* * * * 1/2/3", "bad_field/day of week: bad day of week field \"1/2/3\": \"1/2/3\" has more than one /"),
        ("1-2-3 * * * *", "bad_field/minute: bad minute field \"1-2-3\": \"1-2-3\" has more than one -"),
        ("1,,2 * * * *", "bad_field/minute: bad minute field \"1,,2\": a list item is empty"),
        ("1, * * * *", "bad_field/minute: bad minute field \"1,\": a list item is empty"),
        ("5- * * * *", "bad_field/minute: bad minute field \"5-\": a value is missing"),
        ("-5 * * * *", "bad_field/minute: bad minute field \"-5\": a value is missing"),
        ("* * L * *", "bad_field/day of month: bad day of month field \"L\": L, W, # and ? are not supported in v1"),
        ("* * 15W * *", "bad_field/day of month: bad day of month field \"15W\": L, W, # and ? are not supported in v1"),
        ("* * * * 5#3", "bad_field/day of week: bad day of week field \"5#3\": L, W, # and ? are not supported in v1"),
        ("* * ? * MON", "bad_field/day of month: bad day of month field \"?\": L, W, # and ? are not supported in v1"),
    ];
    for (input, want) in cases {
        assert_eq!(refusal(input), want, "{input}");
    }
    assert!(!cron::is_valid("61 * * * *"));
    assert!(cron::is_valid("0 0 30 2 *"));
}
