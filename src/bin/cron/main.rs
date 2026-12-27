//! The `cron` command: lists run times of a cron expression, validates and describes it.
//! It never runs anything.

mod args;
#[cfg(test)]
mod tests;

use std::io::Write;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use args::Cmd;
use cron::{Error, Schedule, Time, SEARCH_YEARS};

/// The most run times one command lists.
const MAX_COUNT: u64 = 1000;

/// What a run printed and how it ends.
#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub stdout: String,
    pub stderr: String,
    pub code: u8,
}

impl Outcome {
    fn ok(stdout: String) -> Outcome {
        Outcome {
            stdout,
            stderr: String::new(),
            code: 0,
        }
    }

    /// A usage error (exit status 2), already worded.
    fn usage(stderr: String) -> Outcome {
        Outcome {
            stdout: String::new(),
            stderr,
            code: 2,
        }
    }
}

/// Runs a command line (without the program name) without touching the terminal or the
/// clock; `now` stands in for an omitted `--from`.
pub fn run_args(args: &[String], now: Time) -> Outcome {
    match args::parse(args) {
        Ok(c) => run(c, now),
        Err(o) => o,
    }
}

fn run(c: Cmd, now: Time) -> Outcome {
    match c {
        Cmd::Next(a) => runs(&a, now, true),
        Cmd::Prev(a) => runs(&a, now, false),
        Cmd::Validate(a) => validate(&a.expr, a.json),
        Cmd::Describe(a) => describe(&a.expr, a.json),
    }
}

/// An error about the input: JSON on standard output with `--json`, else one line on
/// standard error. Exit status 1.
fn failure(body: &ErrorBody, json: bool) -> Outcome {
    if json {
        Outcome {
            stdout: format!("{{\"error\":{}}}\n", body.json()),
            stderr: String::new(),
            code: 1,
        }
    } else {
        Outcome {
            stdout: String::new(),
            stderr: format!("error: {}\n", body.message),
            code: 1,
        }
    }
}

fn runs(a: &args::RunArgs, now: Time, forward: bool) -> Outcome {
    if a.count == 0 || a.count > MAX_COUNT {
        return Outcome::usage(format!(
            "error: --count must be from 1 to {MAX_COUNT}\n\nFor more information, try '--help'.\n"
        ));
    }
    let s = match cron::parse(&a.expr) {
        Ok(s) => s,
        Err(e) => return failure(&ErrorBody::from_error(&e, &a.expr), a.json),
    };
    let start = match &a.from {
        None => now,
        Some(text) => match cron::parse_time(text) {
            Ok(t) => t,
            Err(e) => return failure(&ErrorBody::from_error(&e, text), a.json),
        },
    };
    let count = a.count as usize;
    let found = if forward {
        s.next_runs(start, count)
    } else {
        s.previous_runs(start, count)
    };
    if found.is_empty() {
        let direction = if forward { "after" } else { "before" };
        let body = ErrorBody {
            code: "no_runs",
            field: "",
            message: format!(
                "\"{}\" has no run within {SEARCH_YEARS} years {direction} {start}",
                a.expr
            ),
            input: a.expr.clone(),
        };
        return failure(&body, a.json);
    }
    let found: Vec<String> = found.iter().map(Time::to_string).collect();
    if a.json {
        let runs: Vec<String> = found.iter().map(|t| json_str(t)).collect();
        return Outcome::ok(format!(
            "{{\"expression\":{},\"fields\":{},\"from\":{},\"runs\":[{}]}}\n",
            json_str(&s.source),
            json_str(&s.fields),
            json_str(&start.to_string()),
            runs.join(",")
        ));
    }
    Outcome::ok(format!("{}\n", found.join("\n")))
}

fn validate(expr: &str, json: bool) -> Outcome {
    let s = match cron::parse(expr) {
        Ok(s) => s,
        Err(e) if json => {
            return Outcome {
                stdout: format!(
                    "{{\"valid\":false,\"error\":{}}}\n",
                    ErrorBody::from_error(&e, expr).json()
                ),
                stderr: String::new(),
                code: 1,
            }
        }
        Err(e) => return failure(&ErrorBody::from_error(&e, expr), false),
    };
    let possible = s.is_possible();
    if json {
        return Outcome::ok(format!(
            "{{\"valid\":true,\"expression\":{},\"fields\":{},\"has_seconds\":{},\"possible\":{possible},\"description\":{}}}\n",
            json_str(&s.source),
            json_str(&s.fields),
            s.has_seconds,
            json_str(&s.describe())
        ));
    }
    let note = if possible {
        ""
    } else {
        "\nnote: it never runs, since no date matches"
    };
    Outcome::ok(format!("valid: {}\n{}{note}\n", s.fields, s.describe()))
}

fn describe(expr: &str, json: bool) -> Outcome {
    let s: Schedule = match cron::parse(expr) {
        Ok(s) => s,
        Err(e) => return failure(&ErrorBody::from_error(&e, expr), json),
    };
    if json {
        return Outcome::ok(format!(
            "{{\"expression\":{},\"fields\":{},\"description\":{}}}\n",
            json_str(&s.source),
            json_str(&s.fields),
            json_str(&s.describe())
        ));
    }
    Outcome::ok(format!("{}\n", s.describe()))
}

/// The `error` object of JSON output.
struct ErrorBody {
    code: &'static str,
    field: &'static str,
    message: String,
    input: String,
}

impl ErrorBody {
    fn from_error(e: &Error, input: &str) -> ErrorBody {
        ErrorBody {
            code: e.code(),
            field: e.field(),
            message: e.message(),
            input: input.to_string(),
        }
    }

    fn json(&self) -> String {
        format!(
            "{{\"code\":{},\"field\":{},\"message\":{},\"input\":{}}}",
            json_str(self.code),
            json_str(self.field),
            json_str(&self.message),
            json_str(&self.input)
        )
    }
}

/// `s` as a JSON string: quotes, backslashes and control characters escaped, everything else
/// written as is.
fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The current UTC time from the system clock.
fn now() -> Time {
    let seconds = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_secs()).unwrap_or(i64::MAX),
        Err(e) => -i64::try_from(e.duration().as_secs()).unwrap_or(i64::MAX),
    };
    Time::from_unix(seconds).unwrap_or(Time {
        year: 1970,
        month: 1,
        day: 1,
        hour: 0,
        minute: 0,
        second: 0,
    })
}

fn main() -> ExitCode {
    // Arguments that are not UTF-8 are read with replacement characters.
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let o = run_args(&args, now());
    if !o.stdout.is_empty() && std::io::stdout().write_all(o.stdout.as_bytes()).is_err() {
        return ExitCode::from(1);
    }
    if !o.stderr.is_empty() {
        let _ = writeln!(std::io::stderr(), "{}", o.stderr.trim_end());
    }
    ExitCode::from(o.code)
}
