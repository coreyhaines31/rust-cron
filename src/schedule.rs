use crate::{parse_field, Error, Field};

/// A parsed cron expression. `source` is the expression as given (trimmed) and `fields` the
/// fields it stands for, with shortcuts expanded and single spaces, such as `"0 0 * * *"` for
/// `@daily`. A 5-field expression has `has_seconds == false` and a `second` field of `0`.
///
/// Days follow Vixie cron: when both `day_of_month` and `day_of_week` are restricted, a day
/// matches if either one matches. A field counts as unrestricted when its text starts with `*`
/// (so `*/2` in day of month still means "and"), as in Vixie cron.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schedule {
    pub source: String,
    pub fields: String,
    pub has_seconds: bool,
    pub second: Field,
    pub minute: Field,
    pub hour: Field,
    pub day_of_month: Field,
    pub month: Field,
    pub day_of_week: Field,
}

const SHORTCUTS: &[(&str, &str)] = &[
    ("@yearly", "0 0 1 1 *"),
    ("@annually", "0 0 1 1 *"),
    ("@monthly", "0 0 1 * *"),
    ("@weekly", "0 0 * * 0"),
    ("@daily", "0 0 * * *"),
    ("@midnight", "0 0 * * *"),
    ("@hourly", "0 * * * *"),
];

/// The fields a shortcut stands for, such as `Some("0 0 * * *")` for `@daily` (any case,
/// surrounding spaces ignored), or `None` when `name` is not a shortcut.
pub fn shortcut(name: &str) -> Option<&'static str> {
    let n = name.trim_ascii();
    SHORTCUTS
        .iter()
        .find(|(short, _)| n.eq_ignore_ascii_case(short))
        .map(|&(_, fields)| fields)
}

/// Parses a cron expression: 5 fields (minute, hour, day of month, month, day of week), 6
/// fields with seconds first, or a shortcut such as `@daily`. Fields take `*`, numbers, lists
/// (`1,2,3`), ranges (`1-5`), steps (`*/15`, `1-10/2`, `5/15`), month names `JAN`-`DEC` and day
/// names `SUN`-`SAT` (any case). Day of week takes 0-7, where both 0 and 7 are Sunday.
pub fn parse(input: &str) -> Result<Schedule, Error> {
    let source = input.replace('\t', " ").trim_ascii().to_string();
    if source.is_empty() {
        return Err(Error::Empty);
    }
    let text = if source.starts_with('@') {
        shortcut(&source).ok_or_else(|| Error::UnknownShortcut {
            input: source.clone(),
            reason: if source.eq_ignore_ascii_case("@reboot") {
                "@reboot runs at startup and has no run times".into()
            } else {
                "use @yearly, @annually, @monthly, @weekly, @daily, @midnight or @hourly".into()
            },
        })?
    } else {
        source.as_str()
    };
    let words: Vec<&str> = text.split(' ').filter(|w| !w.is_empty()).collect();
    if words.len() != 5 && words.len() != 6 {
        return Err(Error::FieldCount {
            input: source.clone(),
            count: words.len(),
        });
    }
    let has_seconds = words.len() == 6;
    let (second, rest) = if has_seconds {
        (parse_field(0, words[0])?, &words[1..])
    } else {
        (parse_field(0, "0")?, &words[..])
    };
    Ok(Schedule {
        fields: words.join(" "),
        has_seconds,
        second,
        minute: parse_field(1, rest[0])?,
        hour: parse_field(2, rest[1])?,
        day_of_month: parse_field(3, rest[2])?,
        month: parse_field(4, rest[3])?,
        day_of_week: parse_field(5, rest[4])?,
        source,
    })
}

/// Parses `input` and reports only whether it is a valid expression.
pub fn is_valid(input: &str) -> bool {
    parse(input).is_ok()
}
