use crate::{Field, Schedule};

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

fn month_name(v: u64) -> &'static str {
    MONTHS[v as usize - 1]
}

fn day_name(v: u64) -> &'static str {
    DAYS[v as usize % 7]
}

fn ordinal(n: u64) -> String {
    let suffix = match (n % 100, n % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// `a`, `a and b`, `a, b and c` (or the same with `or`).
fn joined(items: &[String], word: &str) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} {word} {last}", init.join(", ")),
    }
}

fn and_list(items: &[String]) -> String {
    joined(items, "and")
}

fn or_list(items: &[String]) -> String {
    joined(items, "or")
}

fn shown(values: &[u64], name: impl Fn(u64) -> String) -> Vec<String> {
    values.iter().map(|&v| name(v)).collect()
}

/// The values when every part is one value, in the order written.
fn singles(f: &Field) -> Option<Vec<u64>> {
    f.parts
        .iter()
        .map(|p| (p.first == p.last).then_some(p.first))
        .collect()
}

fn single(f: &Field) -> Option<u64> {
    match f.parts.as_slice() {
        [p] if p.first == p.last => Some(p.first),
        _ => None,
    }
}

/// `*` on its own: every value.
fn every(f: &Field) -> bool {
    matches!(f.parts.as_slice(), [p] if p.star && p.step == 1)
}

/// `*/n` on its own: the step, else 0.
fn star_step(f: &Field) -> u64 {
    match f.parts.as_slice() {
        [p] if p.star && p.step > 1 => p.step,
        _ => 0,
    }
}

/// A single `A-B` range with no step: its bounds.
fn plain_range(f: &Field) -> Option<(u64, u64)> {
    match f.parts.as_slice() {
        [p] if !p.star && p.step == 1 => Some((p.first, p.last)),
        _ => None,
    }
}

fn plural(n: u64, unit: &str) -> String {
    if n == 1 {
        format!("{n} {unit}")
    } else {
        format!("{n} {unit}s")
    }
}

/// A phrase for a second, minute or hour field.
fn unit_phrase(f: &Field, unit: &str) -> String {
    if let [p] = f.parts.as_slice() {
        return if p.star {
            if p.step == 1 {
                format!("every {unit}")
            } else {
                format!("every {} {unit}s", p.step)
            }
        } else if p.first == p.last {
            format!("at {unit} {}", p.first)
        } else if p.step == 1 {
            format!("every {unit} from {} through {}", p.first, p.last)
        } else {
            format!(
                "every {} {unit}s from {} through {}",
                p.step, p.first, p.last
            )
        };
    }
    match singles(f) {
        Some(vs) => format!("at {unit}s {}", and_list(&shown(&vs, |v| v.to_string()))),
        None => format!("at {unit}s {}", f.text),
    }
}

fn clock(h: u64, m: u64, sec: u64) -> String {
    if sec != 0 {
        format!("{h:02}:{m:02}:{sec:02}")
    } else {
        format!("{h:02}:{m:02}")
    }
}

fn time_phrase(s: &Schedule) -> Vec<String> {
    let zero_second = single(&s.second) == Some(0);
    // Fixed times of day: "At 09:00" or "At 09:00 and 17:00".
    if let (Some(sec), Some(m), Some(hours)) =
        (single(&s.second), single(&s.minute), singles(&s.hour))
    {
        return vec![format!(
            "At {}",
            and_list(&shown(&hours, |h| clock(h, m, sec)))
        )];
    }
    let mut out = Vec::new();
    // Minutes past every hour (or every nth hour).
    if zero_second && (every(&s.hour) || star_step(&s.hour) > 0) {
        if let Some(m) = single(&s.minute) {
            let n = star_step(&s.hour);
            if m == 0 {
                return vec![if n == 0 {
                    "Every hour".to_string()
                } else {
                    format!("Every {n} hours")
                }];
            }
            out.push(format!("At {} past the hour", plural(m, "minute")));
            if n > 0 {
                out.push(format!("every {n} hours"));
            }
            return out;
        }
    }
    if !zero_second {
        match single(&s.second) {
            Some(sec) if every(&s.minute) => {
                out.push(format!("at {} past the minute", plural(sec, "second")));
            }
            _ => out.push(unit_phrase(&s.second, "second")),
        }
    }
    if let Some(m) = single(&s.minute) {
        out.push(format!("at {} past the hour", plural(m, "minute")));
    } else if zero_second || !every(&s.minute) {
        // With seconds already named, `*` minutes go without saying.
        out.push(unit_phrase(&s.minute, "minute"));
    }
    if every(&s.hour) {
        return out;
    }
    if let Some(h) = single(&s.hour) {
        out.push(format!("between {h:02}:00 and {h:02}:59"));
    } else if let Some((first, last)) = plain_range(&s.hour) {
        out.push(format!("between {first:02}:00 and {last:02}:59"));
    } else if let Some(hours) = singles(&s.hour) {
        out.push(format!(
            "during hours {}",
            and_list(&shown(&hours, |h| format!("{h:02}")))
        ));
    } else {
        out.push(unit_phrase(&s.hour, "hour"));
    }
    out
}

fn day_of_month_phrase(f: &Field) -> String {
    if let Some(d) = single(f) {
        return format!("on day {d} of the month");
    }
    if let Some(ds) = singles(f) {
        return format!(
            "on days {} of the month",
            and_list(&shown(&ds, |d| d.to_string()))
        );
    }
    if let [p] = f.parts.as_slice() {
        return if p.star {
            format!("on every {} day of the month", ordinal(p.step))
        } else if p.step == 1 {
            format!("on days {} through {} of the month", p.first, p.last)
        } else {
            format!(
                "on every {} day from day {} through {} of the month",
                ordinal(p.step),
                p.first,
                p.last
            )
        };
    }
    format!("on days {} of the month", f.text)
}

/// Weekdays as a noun: "Monday", "Monday or Friday", "Monday through Friday".
fn weekdays(f: &Field) -> String {
    let name = |d| day_name(d).to_string();
    if let Some(ds) = singles(f) {
        return or_list(&shown(&ds, name));
    }
    if let Some((first, last)) = plain_range(f) {
        return format!("{} through {}", day_name(first), day_name(last));
    }
    or_list(&shown(&f.values(), name))
}

fn day_of_week_phrase(f: &Field) -> String {
    if let Some(ds) = singles(f) {
        return format!("on {}", and_list(&shown(&ds, |d| day_name(d).to_string())));
    }
    if plain_range(f).is_some() {
        return weekdays(f);
    }
    format!("on {}", weekdays(f))
}

fn month_phrase(f: &Field) -> String {
    let name = |m| month_name(m).to_string();
    if let Some(ms) = singles(f) {
        return format!("in {}", and_list(&shown(&ms, name)));
    }
    if let [p] = f.parts.as_slice() {
        if p.star {
            return format!("in every {} month", ordinal(p.step));
        }
        if p.step == 1 {
            return format!("{} through {}", month_name(p.first), month_name(p.last));
        }
    }
    format!("in {}", and_list(&shown(&f.values(), name)))
}

fn day_phrases(s: &Schedule) -> Vec<String> {
    let dom = !every(&s.day_of_month);
    let dow = !every(&s.day_of_week);
    // "on January 1"
    if !dow {
        if let (Some(d), Some(m)) = (single(&s.day_of_month), single(&s.month)) {
            return vec![format!("on {} {d}", month_name(m))];
        }
    }
    let mut out = Vec::new();
    if dom && dow {
        let link = if s.day_of_month.star || s.day_of_week.star {
            format!("if it is {}", weekdays(&s.day_of_week))
        } else {
            format!("or {}", day_of_week_phrase(&s.day_of_week))
        };
        out.push(format!("{} {link}", day_of_month_phrase(&s.day_of_month)));
    } else if dom {
        out.push(day_of_month_phrase(&s.day_of_month));
    } else if dow {
        out.push(day_of_week_phrase(&s.day_of_week));
    }
    if !every(&s.month) {
        out.push(month_phrase(&s.month));
    }
    out
}

impl Schedule {
    /// The schedule in plain English, such as `"At 09:00 on Monday"` or
    /// `"Every 15 minutes, between 09:00 and 17:59, Monday through Friday"`. Times are
    /// 24-hour. A schedule that never runs says so at the end.
    pub fn describe(&self) -> String {
        let mut out = String::new();
        for p in time_phrase(self).into_iter().chain(day_phrases(self)) {
            if out.is_empty() {
                // Capitalize the first phrase.
                let mut chars = p.chars();
                if let Some(c) = chars.next() {
                    out.push(c.to_ascii_uppercase());
                    out.push_str(chars.as_str());
                }
            } else if p.starts_with("on ") || p.starts_with("in ") {
                out.push(' ');
                out.push_str(&p);
            } else {
                out.push_str(", ");
                out.push_str(&p);
            }
        }
        if !self.is_possible() {
            out.push_str(" (never runs: no such date)");
        }
        out
    }
}
