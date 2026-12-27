use crate::time::at_second;
use crate::{
    civil_from_days, days_from_civil, weekday_of_days, Schedule, Time, MAX_YEAR, MIN_YEAR,
};

/// How many years [`Schedule::next_after`] and [`Schedule::previous_before`] look ahead or
/// back. The Gregorian calendar repeats every 400 years, so a schedule with no run in this
/// window, such as `0 0 30 2 *` (February 30), never runs. The search also stops at the years
/// 1 and 9999.
pub const SEARCH_YEARS: u64 = 400;

impl Schedule {
    /// Whether a date matches the month, day-of-month and day-of-week fields. `weekday` is 0
    /// for Sunday. When both day fields are restricted (neither starts with `*`), either may
    /// match.
    pub fn day_matches(&self, month: u64, day: u64, weekday: u64) -> bool {
        if !self.month.has(month) {
            return false;
        }
        let by_day = self.day_of_month.has(day);
        let by_weekday = self.day_of_week.has(weekday);
        if self.day_of_month.star || self.day_of_week.star {
            by_day && by_weekday
        } else {
            by_day || by_weekday
        }
    }

    /// Whether the schedule runs at `t`, to the second (a 5-field schedule runs at second 0).
    pub fn matches(&self, t: Time) -> bool {
        self.second.has(t.second)
            && self.minute.has(t.minute)
            && self.hour.has(t.hour)
            && self.day_matches(t.month, t.day, t.weekday())
    }

    /// The first time of day at or after `begin` (seconds since midnight) the time fields
    /// allow.
    fn first_time_from(&self, begin: u64) -> Option<u64> {
        let (bh, bm, bs) = (begin / 3600, begin / 60 % 60, begin % 60);
        for h in (bh..24).filter(|&h| self.hour.has(h)) {
            let m0 = if h == bh { bm } else { 0 };
            for m in (m0..60).filter(|&m| self.minute.has(m)) {
                let s0 = if h == bh && m == bm { bs } else { 0 };
                if let Some(sec) = (s0..60).find(|&s| self.second.has(s)) {
                    return Some(h * 3600 + m * 60 + sec);
                }
            }
        }
        None
    }

    /// The last time of day at or before `end` (seconds since midnight) the time fields allow.
    fn last_time_until(&self, end: u64) -> Option<u64> {
        let (eh, em, es) = (end / 3600, end / 60 % 60, end % 60);
        for h in (0..=eh).rev().filter(|&h| self.hour.has(h)) {
            let m_top = if h == eh { em } else { 59 };
            for m in (0..=m_top).rev().filter(|&m| self.minute.has(m)) {
                let s_top = if h == eh && m == em { es } else { 59 };
                if let Some(sec) = (0..=s_top).rev().find(|&s| self.second.has(s)) {
                    return Some(h * 3600 + m * 60 + sec);
                }
            }
        }
        None
    }

    /// The first run strictly after `t`, or `None` when there is none within
    /// [`SEARCH_YEARS`] (or before the end of year 9999).
    pub fn next_after(&self, t: Time) -> Option<Time> {
        let mut day = t.days();
        let mut begin = t.second_of_day() + 1;
        if begin == 86400 {
            day += 1;
            begin = 0;
        }
        let last = days_from_civil((t.year + SEARCH_YEARS).min(MAX_YEAR), 12, 31);
        while day <= last {
            let d = civil_from_days(day);
            if !self.month.has(d.month) {
                // Skip to the first of the next month.
                day = if d.month == 12 {
                    days_from_civil(d.year + 1, 1, 1)
                } else {
                    days_from_civil(d.year, d.month + 1, 1)
                };
                begin = 0;
                continue;
            }
            if self.day_matches(d.month, d.day, weekday_of_days(day)) {
                if let Some(sod) = self.first_time_from(begin) {
                    return Some(at_second(day, sod));
                }
            }
            day += 1;
            begin = 0;
        }
        None
    }

    /// The last run strictly before `t`, or `None` when there is none within
    /// [`SEARCH_YEARS`] (or after the start of year 1).
    pub fn previous_before(&self, t: Time) -> Option<Time> {
        let mut day = t.days();
        let sod = t.second_of_day();
        let mut end = 86399;
        if sod == 0 {
            day -= 1;
        } else {
            end = sod - 1;
        }
        let first_year = if t.year > SEARCH_YEARS + MIN_YEAR {
            t.year - SEARCH_YEARS
        } else {
            MIN_YEAR
        };
        let first = days_from_civil(first_year, 1, 1);
        while day >= first {
            let d = civil_from_days(day);
            if !self.month.has(d.month) {
                // Skip to the last day of the previous month.
                day = days_from_civil(d.year, d.month, 1) - 1;
                end = 86399;
                continue;
            }
            if self.day_matches(d.month, d.day, weekday_of_days(day)) {
                if let Some(found) = self.last_time_until(end) {
                    return Some(at_second(day, found));
                }
            }
            day -= 1;
            end = 86399;
        }
        None
    }

    /// Up to `count` runs strictly after `t`, earliest first. Fewer come back when the search
    /// window runs out; none for a schedule that never runs.
    pub fn next_runs(&self, t: Time, count: usize) -> Vec<Time> {
        walk(t, count, |from| self.next_after(from))
    }

    /// Up to `count` runs strictly before `t`, latest first. Fewer come back when the search
    /// window runs out; none for a schedule that never runs.
    pub fn previous_runs(&self, t: Time, count: usize) -> Vec<Time> {
        walk(t, count, |from| self.previous_before(from))
    }

    /// Whether the schedule ever runs. It does not when its days cannot exist, as in
    /// `0 0 30 2 *` or `0 0 31 4,6,9,11 *`.
    pub fn is_possible(&self) -> bool {
        // Any 400 consecutive years cover every date and weekday combination.
        self.next_after(Time {
            year: 1999,
            month: 12,
            day: 31,
            hour: 23,
            minute: 59,
            second: 59,
        })
        .is_some()
    }
}

/// Steps from `t` up to `count` times, stopping early when `step` finds nothing. It never
/// searches past the last run it needs.
fn walk(mut t: Time, count: usize, step: impl Fn(Time) -> Option<Time>) -> Vec<Time> {
    let mut out = Vec::new();
    while out.len() < count {
        let Some(n) = step(t) else { break };
        out.push(n);
        t = n;
    }
    out
}
