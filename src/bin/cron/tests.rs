use super::{run_args, Outcome};

fn cron_cli(args: &[&str]) -> Outcome {
    let now = cron::parse_time("2026-12-26T08:00:00").unwrap();
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    run_args(&args, now)
}

/// The clap-style block a usage error prints for `usage`.
fn usage_block(head: &str, usage: &str) -> String {
    format!("error: {head}\n\nUsage: {usage}\n\nFor more information, try '--help'.\n")
}

#[test]
fn next_lists_run_times_one_per_line() {
    let o = cron_cli(&[
        "next",
        "*/15 9-17 * * MON-FRI",
        "--from",
        "2026-12-26T08:00:00",
        "--count",
        "5",
    ]);
    assert_eq!(o.code, 0);
    assert_eq!(
        o.stdout,
        "2026-12-28T09:00:00\n2026-12-28T09:15:00\n2026-12-28T09:30:00\n2026-12-28T09:45:00\n2026-12-28T10:00:00\n"
    );
    assert_eq!(o.stderr, "");
}

#[test]
fn next_starts_from_now_and_lists_5_by_default() {
    let o = cron_cli(&["next", "@daily"]);
    assert_eq!(o.stdout.lines().count(), 5);
    assert!(o.stdout.starts_with("2026-12-27T00:00:00\n"));
}

#[test]
fn next_json() {
    let o = cron_cli(&["next", "@weekly", "--count", "2", "--json"]);
    assert_eq!(o.code, 0);
    assert_eq!(
        o.stdout,
        "{\"expression\":\"@weekly\",\"fields\":\"0 0 * * 0\",\"from\":\"2026-12-26T08:00:00\",\"runs\":[\"2026-12-27T00:00:00\",\"2027-01-03T00:00:00\"]}\n"
    );
}

#[test]
fn prev_lists_earlier_runs_latest_first() {
    let o = cron_cli(&[
        "prev",
        "0 0 1 * *",
        "--from",
        "2026-12-26T08:00:00",
        "--count",
        "2",
    ]);
    assert_eq!(o.code, 0);
    assert_eq!(o.stdout, "2026-12-01T00:00:00\n2026-11-01T00:00:00\n");
    // One by default, and fewer when the calendar runs out.
    assert_eq!(
        cron_cli(&["prev", "@daily"]).stdout,
        "2026-12-26T00:00:00\n"
    );
    let o = cron_cli(&["prev", "0 0 1 1 *", "--from", "0001-06-01", "--count", "3"]);
    assert_eq!(o.stdout, "0001-01-01T00:00:00\n");
}

#[test]
fn validate_shows_the_expansion_and_description() {
    let o = cron_cli(&["validate", "0 0 1 * *"]);
    assert_eq!(o.code, 0);
    assert_eq!(
        o.stdout,
        "valid: 0 0 1 * *\nAt 00:00 on day 1 of the month\n"
    );
    let j = cron_cli(&["validate", "@hourly", "--json"]);
    assert_eq!(
        j.stdout,
        "{\"valid\":true,\"expression\":\"@hourly\",\"fields\":\"0 * * * *\",\"has_seconds\":false,\"possible\":true,\"description\":\"Every hour\"}\n"
    );
    let never = cron_cli(&["validate", "0 0 30 2 *"]);
    assert_eq!(never.code, 0);
    assert_eq!(
        never.stdout,
        "valid: 0 0 30 2 *\nAt 00:00 on February 30 (never runs: no such date)\nnote: it never runs, since no date matches\n"
    );
    let j = cron_cli(&["validate", "0 0 30 2 *", "--json"]);
    assert!(j.stdout.contains("\"possible\":false"));
    let s = cron_cli(&["validate", "30 */20 * * * *", "--json"]);
    assert!(s.stdout.contains("\"has_seconds\":true"));
}

#[test]
fn describe_prints_plain_english() {
    assert_eq!(cron_cli(&["describe", "@daily"]).stdout, "At 00:00\n");
    assert_eq!(
        cron_cli(&["describe", "0 9 * * MON", "--json"]).stdout,
        "{\"expression\":\"0 9 * * MON\",\"fields\":\"0 9 * * MON\",\"description\":\"At 09:00 on Monday\"}\n"
    );
    assert_eq!(
        cron_cli(&["describe", "  @DAILY  ", "--json"]).stdout,
        "{\"expression\":\"@DAILY\",\"fields\":\"0 0 * * *\",\"description\":\"At 00:00\"}\n"
    );
}

#[test]
fn invalid_expressions_exit_1_and_name_the_field() {
    let o = cron_cli(&["validate", "0 25 * * *"]);
    assert_eq!(o.code, 1);
    assert_eq!(o.stdout, "");
    assert_eq!(
        o.stderr,
        "error: bad hour field \"25\": 25 is out of range 0-23\n"
    );
    let j = cron_cli(&["validate", "0 25 * * *", "--json"]);
    assert_eq!(j.code, 1);
    assert_eq!(
        j.stdout,
        "{\"valid\":false,\"error\":{\"code\":\"bad_field\",\"field\":\"hour\",\"message\":\"bad hour field \\\"25\\\": 25 is out of range 0-23\",\"input\":\"0 25 * * *\"}}\n"
    );
    assert_eq!(cron_cli(&["next", "* * * *"]).code, 1);
    assert_eq!(cron_cli(&["describe", "@reboot"]).code, 1);
    let d = cron_cli(&["describe", "* * * * 9", "--json"]);
    assert_eq!(d.code, 1);
    assert!(d
        .stdout
        .starts_with("{\"error\":{\"code\":\"bad_field\",\"field\":\"day of week\","));
}

#[test]
fn json_errors_keep_the_input_as_given_and_escape_it() {
    let o = cron_cli(&[
        "validate",
        "a\u{8}b\u{c}c\nd\re\u{1f}\t\"\\\u{7f}/é",
        "--json",
    ]);
    assert_eq!(
        o.stdout,
        "{\"valid\":false,\"error\":{\"code\":\"field_count\",\"field\":\"\",\"message\":\"\\\"a\\bb\\fc\\nd\\re\\u001f \\\"\\\\\u{7f}/é\\\" has 2 fields; expected 5 (minute hour day-of-month month day-of-week) or 6 with seconds first\",\"input\":\"a\\bb\\fc\\nd\\re\\u001f\\t\\\"\\\\\u{7f}/é\"}}\n"
    );
}

#[test]
fn bad_times_exit_1() {
    let o = cron_cli(&["next", "@daily", "--from", "2026-02-30"]);
    assert_eq!(o.code, 1);
    assert_eq!(
        o.stderr,
        "error: bad time \"2026-02-30\": the day must be from 1 to 28 in that month\n"
    );
    assert_eq!(
        cron_cli(&["prev", "@daily", "--from", "2026-12-26T09:00+01:00"]).code,
        1
    );
    let j = cron_cli(&["next", "@daily", "--json", "--from", "2026-02-30"]);
    assert_eq!(
        j.stdout,
        "{\"error\":{\"code\":\"bad_time\",\"field\":\"\",\"message\":\"bad time \\\"2026-02-30\\\": the day must be from 1 to 28 in that month\",\"input\":\"2026-02-30\"}}\n"
    );
}

#[test]
fn no_run_found_exits_1() {
    let o = cron_cli(&["next", "0 0 30 2 *", "--from", "2026-01-01"]);
    assert_eq!(o.code, 1);
    assert_eq!(
        o.stderr,
        "error: \"0 0 30 2 *\" has no run within 400 years after 2026-01-01T00:00:00\n"
    );
    let j = cron_cli(&["prev", "0 0 31 4 *", "--json"]);
    assert_eq!(j.code, 1);
    assert_eq!(
        j.stdout,
        "{\"error\":{\"code\":\"no_runs\",\"field\":\"\",\"message\":\"\\\"0 0 31 4 *\\\" has no run within 400 years before 2026-12-26T08:00:00\",\"input\":\"0 0 31 4 *\"}}\n"
    );
}

#[test]
fn count_out_of_range_is_a_usage_error_checked_first() {
    let want = "error: --count must be from 1 to 1000\n\nFor more information, try '--help'.\n";
    for count in ["0", "1001", "+0"] {
        let o = cron_cli(&["next", "@daily", "--count", count]);
        assert_eq!((o.code, o.stderr.as_str()), (2, want), "--count {count}");
    }
    // Before the expression or time is read.
    assert_eq!(cron_cli(&["next", "bad", "--count", "1001"]).code, 2);
    assert_eq!(
        cron_cli(&["prev", "@daily", "--json", "--count", "0"]).stdout,
        ""
    );
    assert_eq!(
        cron_cli(&["next", "@daily", "--count", "1000"])
            .stdout
            .lines()
            .count(),
        1000
    );
    assert_eq!(
        cron_cli(&["next", "@daily", "--count", "+0003"])
            .stdout
            .lines()
            .count(),
        3
    );
}

#[test]
fn usage_errors_exit_2_with_clap_style_messages() {
    let root = "cron <COMMAND>";
    let next = "cron next [OPTIONS] <EXPR>";
    let cases: &[(&[&str], String)] = &[
        (&[], usage_block("'cron' requires a subcommand but one was not provided", root)),
        (&["--"], usage_block("'cron' requires a subcommand but one was not provided", root)),
        (&["frobnicate"], usage_block("unrecognized subcommand 'frobnicate'", root)),
        (&[""], usage_block("unrecognized subcommand ''", root)),
        (&["help"], usage_block("unrecognized subcommand 'help'", root)),
        (&["NEXT"], usage_block("unrecognized subcommand 'NEXT'", root)),
        (&["desc"], usage_block("unrecognized subcommand 'desc'", root)),
        (&["nxt"], usage_block("unrecognized subcommand 'nxt'\n\n  tip: a similar subcommand exists: 'next'", root)),
        (&["valdate"], usage_block("unrecognized subcommand 'valdate'\n\n  tip: a similar subcommand exists: 'validate'", root)),
        (&["--json", "next", "@daily"], usage_block("unexpected argument '--json' found", root)),
        (&["--", "next", "@daily"], usage_block("unexpected argument 'next' found", root)),
        (&["-x"], usage_block("unexpected argument '-x' found", root)),
        (&["-Vx"], usage_block("unexpected argument '-x' found", root)),
        (&["--=x"], usage_block("unexpected argument '--=x' found", root)),
        (&["--help=x"], usage_block("unexpected value 'x' for '--help' found; no more were expected", root)),
        (&["--version=1"], usage_block("unexpected value '1' for '--version' found; no more were expected", root)),
        (&["next"], usage_block("the following required arguments were not provided:\n  <EXPR>", next)),
        (&["next", "--"], usage_block("the following required arguments were not provided:\n  <EXPR>", next)),
        (&["next", "--count", "x"], usage_block("the following required arguments were not provided:\n  <EXPR>", next)),
        (&["validate"], usage_block("the following required arguments were not provided:\n  <EXPR>", "cron validate [OPTIONS] <EXPR>")),
        (&["next", "@daily", "--count", "x"], usage_block("invalid value 'x' for '--count <COUNT>': expected a number", next)),
        (&["next", "@daily", "--count="], usage_block("invalid value '' for '--count <COUNT>': expected a number", next)),
        (&["next", "@daily", "--count", "-1"], usage_block("invalid value '-1' for '--count <COUNT>': expected a number", next)),
        (&["next", "@daily", "--count", " 5"], usage_block("invalid value ' 5' for '--count <COUNT>': expected a number", next)),
        (&["next", "@daily", "--count", "18446744073709551616"], usage_block("invalid value '18446744073709551616' for '--count <COUNT>': expected a number at most 18446744073709551615", next)),
        (&["next", "@daily", "--bogus"], usage_block("unexpected argument '--bogus' found\n\n  tip: to pass '--bogus' as a value, use '-- --bogus'", next)),
        (&["next", "@daily", "--bogus=1"], usage_block("unexpected argument '--bogus' found\n\n  tip: to pass '--bogus' as a value, use '-- --bogus'", next)),
        (&["next", "@daily", "-x"], usage_block("unexpected argument '-x' found\n\n  tip: to pass '-x' as a value, use '-- -x'", next)),
        (&["next", "@daily", "-hx"], usage_block("unexpected argument '-x' found\n\n  tip: to pass '-x' as a value, use '-- -x'", next)),
        (&["next", "@daily", "-json"], usage_block("unexpected argument '-j' found\n\n  tip: to pass '-j' as a value, use '-- -j'", next)),
        (&["next", "-5 * * * *"], usage_block("unexpected argument '-5' found\n\n  tip: to pass '-5' as a value, use '-- -5'", next)),
        (&["next", "@daily", "--jsn"], usage_block("unexpected argument '--jsn' found\n\n  tip: a similar argument exists: '--json'", next)),
        (&["next", "@daily", "--Count", "1"], usage_block("unexpected argument '--Count' found\n\n  tip: a similar argument exists: '--count'", next)),
        (&["next", "@daily", "--fro", "x"], usage_block("unexpected argument '--fro' found\n\n  tip: a similar argument exists: '--from'", next)),
        (&["next", "@daily", "--no-json"], usage_block("unexpected argument '--no-json' found\n\n  tip: a similar argument exists: '--json'", next)),
        (&["next", "@daily", "---json"], usage_block("unexpected argument '---json' found\n\n  tip: a similar argument exists: '--json'", next)),
        (&["next", "@daily", "--hel"], usage_block("unexpected argument '--hel' found\n\n  tip: to pass '--hel' as a value, use '-- --hel'", next)),
        (&["next", "@daily", "--j"], usage_block("unexpected argument '--j' found\n\n  tip: to pass '--j' as a value, use '-- --j'", next)),
        (&["next", "@daily", "--JSON"], usage_block("unexpected argument '--JSON' found\n\n  tip: to pass '--JSON' as a value, use '-- --JSON'", next)),
        (&["validate", "@daily", "--count", "5"], usage_block("unexpected argument '--count' found\n\n  tip: to pass '--count' as a value, use '-- --count'", "cron validate [OPTIONS] <EXPR>")),
        (&["next", "a", "b"], usage_block("unexpected argument 'b' found", next)),
        (&["next", "--", "a", "b"], usage_block("unexpected argument 'b' found", next)),
        (&["next", "--from", "--count", "5", "@daily"], usage_block("unexpected argument '@daily' found", next)),
        (&["next", "@daily", "--from"], usage_block("a value is required for '--from <TIME>' but none was supplied", next)),
        (&["next", "@daily", "--count", "1", "--count"], usage_block("a value is required for '--count <COUNT>' but none was supplied", next)),
        (&["next", "@daily", "--count", "2", "--count", "3"], usage_block("the argument '--count <COUNT>' cannot be used multiple times", next)),
        (&["next", "@daily", "--from", "2026-01-01", "--from", "x"], usage_block("the argument '--from <TIME>' cannot be used multiple times", next)),
        (&["next", "@daily", "--json=true"], usage_block("unexpected value 'true' for '--json' found; no more were expected", next)),
        (&["next", "@daily", "--json", "--json="], usage_block("unexpected value '' for '--json' found; no more were expected", next)),
        // The first refusal while reading wins, before a later --help.
        (&["next", "--bogus", "--help"], usage_block("unexpected argument '--bogus' found\n\n  tip: to pass '--bogus' as a value, use '-- --bogus'", next)),
        (&["next", "a", "b", "--help"], usage_block("unexpected argument 'b' found", next)),
        (&["frob", "--help"], usage_block("unrecognized subcommand 'frob'", root)),
    ];
    for (args, want) in cases {
        let o = cron_cli(args);
        assert_eq!(
            (o.code, &o.stdout, &o.stderr),
            (2, &String::new(), want),
            "cron {args:?}"
        );
    }
}

#[test]
fn help_and_version_exit_0_on_stdout() {
    let root = cron_cli(&["--help"]);
    assert_eq!(root.code, 0);
    assert!(root.stdout.starts_with("Parse cron expressions, list their run times and describe them. Never runs anything.\n\nUsage: cron <COMMAND>\n"));
    assert!(root.stdout.ends_with("2 for a usage error.\n"));
    for args in [
        &["-h"][..],
        &["--help", "--bogus"],
        &["--help", "next"],
        &["-hV"],
    ] {
        assert_eq!(cron_cli(args), root, "cron {args:?}");
    }
    let next = cron_cli(&["next", "--help"]);
    assert!(next.stdout.starts_with(
        "List the next run times of an expression.\n\nUsage: cron next [OPTIONS] <EXPR>\n"
    ));
    assert!(next
        .stdout
        .contains("--count <COUNT>  How many run times to list (1 to 1000) [default: 5]\n"));
    for args in [
        &["next", "@daily", "-h"][..],
        &["next", "--help", "--bogus"],
        &["next", "--count", "x", "--help"],
        &["next", "@daily", "-hV"],
    ] {
        assert_eq!(cron_cli(args), next, "cron {args:?}");
    }
    assert!(cron_cli(&["prev", "--help"])
        .stdout
        .contains("[default: 1]"));
    assert!(cron_cli(&["validate", "-h"])
        .stdout
        .starts_with("Check an expression"));
    assert!(cron_cli(&["describe", "-h"])
        .stdout
        .starts_with("Describe an expression"));
    for args in [
        &["--version"][..],
        &["-V"],
        &["-Vh"],
        &["--version", "--help"],
        &["next", "--version"],
        &["next", "-Vh"],
        &["next", "@daily", "--version", "--help"],
    ] {
        let o = cron_cli(args);
        assert_eq!((o.code, o.stdout.as_str()), (0, "0.1.0\n"), "cron {args:?}");
    }
}

#[test]
fn options_go_anywhere_and_take_the_next_word_as_their_value() {
    let o = cron_cli(&["next", "--count", "2", "--from", "2026-01-01", "@daily"]);
    assert_eq!(o.stdout, "2026-01-02T00:00:00\n2026-01-03T00:00:00\n");
    let o = cron_cli(&["next", "@daily", "--count=2", "--from=2026-01-01"]);
    assert_eq!(o.stdout, "2026-01-02T00:00:00\n2026-01-03T00:00:00\n");
    assert_eq!(cron_cli(&["next", "@daily", "--json", "--json"]).code, 0);
    let o = cron_cli(&["next", "@daily", "--from", "--json"]);
    assert_eq!(
        o.stderr,
        "error: bad time \"--json\": expected YYYY-MM-DD, YYYY-MM-DDTHH:MM or YYYY-MM-DDTHH:MM:SS\n"
    );
    // After `--`, and a lone `-`, are expressions.
    let o = cron_cli(&["next", "--", "--help"]);
    assert_eq!(o.code, 1);
    assert!(o.stderr.starts_with("error: \"--help\" has 1 field;"));
    assert!(cron_cli(&["next", "-"])
        .stderr
        .starts_with("error: \"-\" has 1 field;"));
}
