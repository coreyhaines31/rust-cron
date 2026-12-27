//! The command line: subcommands, options, help and usage errors, worded like clap 4 (the
//! style the Blood version's `cli` library writes).

use crate::Outcome;

/// A parsed command line.
#[derive(Debug, PartialEq, Eq)]
pub enum Cmd {
    Next(RunArgs),
    Prev(RunArgs),
    Validate(ExprArgs),
    Describe(ExprArgs),
}

/// Arguments of `next` and `prev`.
#[derive(Debug, PartialEq, Eq)]
pub struct RunArgs {
    pub expr: String,
    pub from: Option<String>,
    pub count: u64,
    pub json: bool,
}

/// Arguments of `validate` and `describe`.
#[derive(Debug, PartialEq, Eq)]
pub struct ExprArgs {
    pub expr: String,
    pub json: bool,
}

const ROOT_USAGE: &str = "cron <COMMAND>";

const ROOT_HELP: &str = r#"Parse cron expressions, list their run times and describe them. Never runs anything.

Usage: cron <COMMAND>

Commands:
  next      List the next run times of an expression.
  prev      List the run times before a time, latest first.
  validate  Check an expression and show what it expands to.
  describe  Describe an expression in plain English.

Options:
  -h, --help     Print help
  -V, --version  Print version

Expressions: 5 fields (minute hour day-of-month month day-of-week), 6 fields with seconds first,
or @yearly, @annually, @monthly, @weekly, @daily, @midnight, @hourly. When both day fields are
restricted, a day matches if either matches (Vixie cron). Times have no zone: UTC or local wall time.

Examples:
  cron next "*/15 9-17 * * MON-FRI" --from 2026-12-26T08:00:00 --count 5
  cron prev "0 0 1 * *" --from 2026-12-26T08:00:00
  cron validate "0 0 1 * *"
  cron describe "@daily" --json

Exit status: 0 on success, 1 for an invalid expression or time or when no run is found,
2 for a usage error.
"#;

const NEXT_HELP: &str = r#"List the next run times of an expression.

Usage: cron next [OPTIONS] <EXPR>

Arguments:
  <EXPR>  A cron expression such as "*/15 9-17 * * MON-FRI" or "@daily"

Options:
      --from <TIME>    Start time, YYYY-MM-DDTHH:MM[:SS] in UTC or local wall time (default: now,
                       UTC)
      --count <COUNT>  How many run times to list (1 to 1000) [default: 5]
      --json           Print JSON instead of text
  -h, --help           Print help
"#;

const PREV_HELP: &str = r#"List the run times before a time, latest first.

Usage: cron prev [OPTIONS] <EXPR>

Arguments:
  <EXPR>  A cron expression

Options:
      --from <TIME>    List runs before this time, YYYY-MM-DDTHH:MM[:SS] (default: now, UTC)
      --count <COUNT>  How many run times to list (1 to 1000) [default: 1]
      --json           Print JSON instead of text
  -h, --help           Print help
"#;

const VALIDATE_HELP: &str = r#"Check an expression and show what it expands to.

Usage: cron validate [OPTIONS] <EXPR>

Arguments:
  <EXPR>  A cron expression

Options:
      --json  Print JSON instead of text
  -h, --help  Print help
"#;

const DESCRIBE_HELP: &str = r#"Describe an expression in plain English.

Usage: cron describe [OPTIONS] <EXPR>

Arguments:
  <EXPR>  A cron expression

Options:
      --json  Print JSON instead of text
  -h, --help  Print help
"#;

/// What one subcommand accepts.
struct Sub {
    name: &'static str,
    help: &'static str,
    /// Whether it takes `--from` and `--count`, and the `--count` default.
    default_count: Option<u64>,
}

const SUBS: [Sub; 4] = [
    Sub {
        name: "next",
        help: NEXT_HELP,
        default_count: Some(5),
    },
    Sub {
        name: "prev",
        help: PREV_HELP,
        default_count: Some(1),
    },
    Sub {
        name: "validate",
        help: VALIDATE_HELP,
        default_count: None,
    },
    Sub {
        name: "describe",
        help: DESCRIBE_HELP,
        default_count: None,
    },
];

impl Sub {
    fn usage(&self) -> String {
        format!("cron {} [OPTIONS] <EXPR>", self.name)
    }

    /// Long option names a typo may be corrected to, in declaration order.
    fn long_names(&self) -> &'static [&'static str] {
        if self.default_count.is_some() {
            &["from", "count", "json"]
        } else {
            &["json"]
        }
    }
}

fn help() -> Outcome {
    Outcome::ok(ROOT_HELP.to_string())
}

fn version() -> Outcome {
    Outcome::ok(format!("{}\n", env!("CARGO_PKG_VERSION")))
}

/// A usage error in clap's block form, exit status 2.
fn usage_error(head: &str, usage: &str) -> Outcome {
    Outcome::usage(format!(
        "error: {head}\n\nUsage: {usage}\n\nFor more information, try '--help'.\n"
    ))
}

/// Parses the arguments after the program name. `Err` holds what to print and the exit status
/// when the line is refused or asks for help or the version.
pub fn parse(args: &[String]) -> Result<Cmd, Outcome> {
    let root_error = |head: String| usage_error(&head, ROOT_USAGE);
    // The first word decides: a subcommand, or a root option that ends the line.
    let Some((t, rest)) = args.split_first() else {
        return Err(missing_subcommand());
    };
    if t == "--" {
        return Err(match rest.first() {
            Some(word) => root_error(format!("unexpected argument '{word}' found")),
            None => missing_subcommand(),
        });
    }
    if let Some(body) = t.strip_prefix("--") {
        let (name, inline) = split_inline(body);
        return Err(match (name, inline) {
            ("help", None) => help(),
            ("version", None) => version(),
            ("help" | "version", Some(value)) => root_error(format!(
                "unexpected value '{value}' for '--{name}' found; no more were expected"
            )),
            _ => root_error(format!(
                "unexpected argument '{}' found",
                long_shown(t, name)
            )),
        });
    }
    if t.len() > 1 && t.starts_with('-') {
        return Err(match short_cluster(t) {
            Ok(Builtin::Help) => help(),
            Ok(Builtin::Version) => version(),
            Err(flag) => root_error(format!("unexpected argument '{flag}' found")),
        });
    }
    let Some(sub) = SUBS.iter().find(|s| s.name == t) else {
        let mut head = format!("unrecognized subcommand '{t}'");
        if let Some(near) = suggest(t, false, SUBS.iter().map(|s| s.name)) {
            head.push_str(&format!("\n\n  tip: a similar subcommand exists: '{near}'"));
        }
        return Err(root_error(head));
    };
    parse_sub(sub, rest)
}

fn missing_subcommand() -> Outcome {
    usage_error(
        "'cron' requires a subcommand but one was not provided",
        ROOT_USAGE,
    )
}

/// `name` and the text after the first `=`, if any.
fn split_inline(body: &str) -> (&str, Option<&str>) {
    match body.split_once('=') {
        Some((name, value)) => (name, Some(value)),
        None => (body, None),
    }
}

/// How an unknown long option is shown: `--name`, or the whole token when the name is empty
/// (`--=x`).
fn long_shown(token: &str, name: &str) -> String {
    if name.is_empty() {
        token.to_string()
    } else {
        format!("--{name}")
    }
}

enum Builtin {
    Help,
    Version,
}

/// A cluster of short flags such as `-h` or `-hV`: the first one decides, but only once every
/// letter is known. `Err` holds the first unknown one, such as `-x`.
fn short_cluster(token: &str) -> Result<Builtin, String> {
    let letters = &token[1..];
    if let Some(c) = letters.chars().find(|c| !matches!(c, 'h' | 'V')) {
        return Err(format!("-{c}"));
    }
    Ok(if letters.starts_with('h') {
        Builtin::Help
    } else {
        Builtin::Version
    })
}

fn parse_sub(sub: &Sub, args: &[String]) -> Result<Cmd, Outcome> {
    let error = |head: String| usage_error(&head, &sub.usage());
    let value_display = |name: &str| {
        if name == "from" {
            "--from <TIME>"
        } else {
            "--count <COUNT>"
        }
    };
    let mut expr: Option<String> = None;
    let mut from: Option<String> = None;
    let mut count: Option<String> = None;
    let mut json = false;
    let mut operands_only = false;
    let mut tokens = args.iter();
    while let Some(t) = tokens.next() {
        if operands_only || t == "-" || !t.starts_with('-') {
            if expr.is_some() {
                return Err(error(format!("unexpected argument '{t}' found")));
            }
            expr = Some(t.clone());
            continue;
        }
        if t == "--" {
            operands_only = true;
            continue;
        }
        let Some(body) = t.strip_prefix("--") else {
            match short_cluster(t) {
                Ok(Builtin::Help) => return Err(Outcome::ok(sub.help.to_string())),
                Ok(Builtin::Version) => return Err(version()),
                Err(flag) => return Err(error(unknown_flag(sub, &flag))),
            }
        };
        let (name, inline) = split_inline(body);
        match name {
            // Every subcommand takes `--json`.
            "help" | "version" | "json" => {
                if let Some(value) = inline {
                    return Err(error(format!(
                        "unexpected value '{value}' for '--{name}' found; no more were expected"
                    )));
                }
                match name {
                    "help" => return Err(Outcome::ok(sub.help.to_string())),
                    "version" => return Err(version()),
                    _ => json = true,
                }
            }
            "from" | "count" if sub.default_count.is_some() => {
                let value = match inline {
                    Some(v) => v.to_string(),
                    None => tokens.next().cloned().ok_or_else(|| {
                        error(format!(
                            "a value is required for '{}' but none was supplied",
                            value_display(name)
                        ))
                    })?,
                };
                let slot = if name == "from" {
                    &mut from
                } else {
                    &mut count
                };
                if slot.is_some() {
                    return Err(error(format!(
                        "the argument '{}' cannot be used multiple times",
                        value_display(name)
                    )));
                }
                *slot = Some(value);
            }
            _ => return Err(error(unknown_flag(sub, &long_shown(t, name)))),
        }
    }
    let Some(expr) = expr else {
        return Err(error(
            "the following required arguments were not provided:\n  <EXPR>".to_string(),
        ));
    };
    Ok(match (sub.name, sub.default_count) {
        ("validate", _) => Cmd::Validate(ExprArgs { expr, json }),
        ("describe", _) => Cmd::Describe(ExprArgs { expr, json }),
        (name, default) => {
            let count = match count {
                None => default.unwrap_or_default(),
                Some(raw) => parse_count(&raw).map_err(|why| {
                    error(format!(
                        "invalid value '{raw}' for '--count <COUNT>': {why}"
                    ))
                })?,
            };
            let a = RunArgs {
                expr,
                from,
                count,
                json,
            };
            if name == "next" {
                Cmd::Next(a)
            } else {
                Cmd::Prev(a)
            }
        }
    })
}

/// The head of an unknown-option error: the closest option name, or how to pass the token as
/// the expression instead.
fn unknown_flag(sub: &Sub, flag: &str) -> String {
    let bare = flag.trim_start_matches('-');
    let allow_exact = flag != format!("--{bare}");
    let mut head = format!("unexpected argument '{flag}' found");
    match suggest(bare, allow_exact, sub.long_names().iter().copied()) {
        Some(near) => head.push_str(&format!("\n\n  tip: a similar argument exists: '--{near}'")),
        None => head.push_str(&format!(
            "\n\n  tip: to pass '{flag}' as a value, use '-- {flag}'"
        )),
    }
    head
}

/// A `--count` value: an optional `+` and decimal digits.
fn parse_count(raw: &str) -> Result<u64, String> {
    let digits = raw.strip_prefix('+').unwrap_or(raw);
    if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return Err("expected a number".to_string());
    }
    digits
        .parse()
        .map_err(|_| format!("expected a number at most {}", u64::MAX))
}

/// The longest name a typo is matched against.
const MAX_SUGGEST_LEN: usize = 64;

/// The candidate closest to `query` within an edit budget that grows with its length (none up
/// to 2 bytes, 2 up to 6, then 3). Ties keep the earlier candidate. `query` itself is offered
/// only with `allow_exact`, for a known name typed with the wrong dashes.
fn suggest<'a>(
    query: &str,
    allow_exact: bool,
    candidates: impl Iterator<Item = &'a str>,
) -> Option<&'a str> {
    let cap = match query.len() {
        0..=2 => 0,
        3..=6 => 2,
        _ => 3,
    };
    if query.is_empty() || query.len() > MAX_SUGGEST_LEN || (cap == 0 && !allow_exact) {
        return None;
    }
    let mut best: Option<(usize, &str)> = None;
    for cand in candidates {
        if cand.is_empty() || (!allow_exact && cand == query) || cand.len() > MAX_SUGGEST_LEN {
            continue;
        }
        let d = edit_distance(cand.as_bytes(), query.as_bytes());
        if d <= cap && best.is_none_or(|(b, _)| d < b) {
            best = Some((d, cand));
        }
    }
    best.map(|(_, name)| name)
}

/// Optimal string alignment distance on bytes: insertions, deletions, substitutions and
/// adjacent transpositions.
fn edit_distance(a: &[u8], b: &[u8]) -> usize {
    let width = b.len() + 1;
    let mut d = vec![0usize; (a.len() + 1) * width];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            d[i * width + j] = if i == 0 || j == 0 {
                i + j
            } else {
                let cost = usize::from(a[i - 1] != b[j - 1]);
                let mut v = (d[(i - 1) * width + j - 1] + cost)
                    .min(d[(i - 1) * width + j] + 1)
                    .min(d[i * width + j - 1] + 1);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    v = v.min(d[(i - 2) * width + j - 2] + 1);
                }
                v
            };
        }
    }
    d[a.len() * width + b.len()]
}
