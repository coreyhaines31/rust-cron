use crate::Error;

/// One comma-separated piece of a field: the values `first`, `first + step`, ... up to `last`.
/// A single value has `first == last`. `star` is set when the piece was `*` or `*/n`. In the
/// day-of-week field the values are as written, so 7 (Sunday) stays 7 here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub first: u64,
    pub last: u64,
    pub step: u64,
    pub star: bool,
}

/// One parsed field. `mask` has bit `v` set for every value `v` the field allows (day of week
/// folds 7 into 0). `star` is set when the text starts with `*`; see [`crate::Schedule`] for
/// how that changes the day-of-month and day-of-week rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub text: String,
    pub mask: u64,
    pub parts: Vec<Part>,
    pub star: bool,
}

impl Field {
    /// Whether the field allows `value`.
    pub fn has(&self, value: u64) -> bool {
        value < 64 && self.mask & (1 << value) != 0
    }

    /// The allowed values in ascending order.
    pub fn values(&self) -> Vec<u64> {
        (0..64).filter(|&v| self.has(v)).collect()
    }
}

/// What a field accepts: its name for messages, the value range, the range `*` covers, and the
/// three-letter names (index 0 is `name_base`).
struct Kind {
    name: &'static str,
    min: u64,
    max: u64,
    star_last: u64,
    names: &'static [&'static str],
    name_base: u64,
}

const MONTH_NAMES: &[&str] = &[
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
];
const DAY_NAMES: &[&str] = &["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];

fn kind(index: usize) -> Kind {
    let plain = |name, min, max| Kind {
        name,
        min,
        max,
        star_last: max,
        names: &[],
        name_base: 0,
    };
    match index {
        0 => plain("second", 0, 59),
        1 => plain("minute", 0, 59),
        2 => plain("hour", 0, 23),
        3 => plain("day of month", 1, 31),
        4 => Kind {
            names: MONTH_NAMES,
            name_base: 1,
            ..plain("month", 1, 12)
        },
        _ => Kind {
            star_last: 6,
            names: DAY_NAMES,
            ..plain("day of week", 0, 7)
        },
    }
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}

fn bad(k: &Kind, text: &str, reason: String) -> Error {
    Error::BadField {
        field: k.name,
        value: text.to_string(),
        reason,
    }
}

/// Reads one value: a number in the field's range, or a month or day name where allowed.
fn value(k: &Kind, text: &str, token: &str) -> Result<u64, Error> {
    if token.is_empty() {
        return Err(bad(k, text, "a value is missing".into()));
    }
    let range = format!("{}-{}", k.min, k.max);
    if all_digits(token) {
        if token.len() > 4 {
            return Err(bad(k, text, format!("{token} is out of range {range}")));
        }
        let n: u64 = token.parse().unwrap_or(u64::MAX);
        if n < k.min || n > k.max {
            return Err(bad(k, text, format!("{n} is out of range {range}")));
        }
        return Ok(n);
    }
    if let Some(i) = k.names.iter().position(|n| token.eq_ignore_ascii_case(n)) {
        return Ok(i as u64 + k.name_base);
    }
    if token.contains(['L', 'W', '#', '?']) {
        return Err(bad(k, text, "L, W, # and ? are not supported in v1".into()));
    }
    let reason = match (k.names.first(), k.names.last()) {
        (Some(first), Some(last)) => format!(
            "\"{token}\" is not a number from {} to {} or a name {first}-{last}",
            k.min, k.max
        ),
        _ => format!("\"{token}\" is not a number from {} to {}", k.min, k.max),
    };
    Err(bad(k, text, reason))
}

/// Reads one comma-separated piece: `*`, `N`, `A-B`, each optionally followed by `/STEP`.
fn part(k: &Kind, text: &str, item: &str) -> Result<Part, Error> {
    if item.is_empty() {
        return Err(bad(k, text, "a list item is empty".into()));
    }
    let pieces: Vec<&str> = item.split('/').collect();
    if pieces.len() > 2 {
        return Err(bad(k, text, format!("\"{item}\" has more than one /")));
    }
    let base = pieces[0];
    let mut step = 1;
    let stepped = pieces.len() == 2;
    if stepped {
        let s = pieces[1];
        if !all_digits(s) {
            return Err(bad(
                k,
                text,
                "the step after / must be a whole number".into(),
            ));
        }
        let span = k.star_last - k.min + 1;
        step = if s.len() > 4 {
            span + 1
        } else {
            s.parse().unwrap_or(span + 1)
        };
        if step == 0 {
            return Err(bad(k, text, "a step of 0 is not allowed".into()));
        }
        if step > span {
            return Err(bad(
                k,
                text,
                format!("the step {step} is larger than the field's {span} values"),
            ));
        }
    }
    if base == "*" {
        return Ok(Part {
            first: k.min,
            last: k.star_last,
            step,
            star: true,
        });
    }
    let bounds: Vec<&str> = base.split('-').collect();
    if bounds.len() > 2 {
        return Err(bad(k, text, format!("\"{base}\" has more than one -")));
    }
    let first = value(k, text, bounds[0])?;
    let last = if bounds.len() == 2 {
        let last = value(k, text, bounds[1])?;
        if last < first {
            return Err(bad(
                k,
                text,
                format!("the range {base} ends before it starts"),
            ));
        }
        last
    } else if stepped {
        // `N/STEP` runs from N to the end of the field.
        first.max(k.star_last)
    } else {
        first
    };
    Ok(Part {
        first,
        last,
        step,
        star: false,
    })
}

/// Parses field number `index` (0 seconds, 1 minute, 2 hour, 3 day of month, 4 month,
/// 5 day of week; anything larger also reads as day of week) from `text`.
pub fn parse_field(index: usize, text: &str) -> Result<Field, Error> {
    let k = kind(index);
    let mut parts = Vec::new();
    let mut mask: u64 = 0;
    for item in text.split(',') {
        let p = part(&k, text, item)?;
        let mut v = p.first;
        while v <= p.last {
            // Day of week 7 is Sunday, the same as 0.
            let bit = if index >= 5 && v == 7 { 0 } else { v };
            mask |= 1 << bit;
            v += p.step;
        }
        parts.push(p);
    }
    Ok(Field {
        text: text.to_string(),
        mask,
        parts,
        star: text.starts_with('*'),
    })
}
