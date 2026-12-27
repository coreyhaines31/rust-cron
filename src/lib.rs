//! Cron expressions: parse one such as `*/15 9-17 * * MON-FRI`, check it, list the next (or
//! previous) run times after a given time, and describe it in plain English.
//!
//! This is a library, not a job runner: it never schedules, waits for or executes anything.
//! It makes no network calls and reads no clock or time zone.
//!
//! ```
//! let s = cron::parse("*/15 9-17 * * MON-FRI").unwrap();
//! let from = cron::parse_time("2026-12-26T08:00:00").unwrap();
//! let runs: Vec<String> = s.next_runs(from, 2).iter().map(|t| t.to_string()).collect();
//! assert_eq!(runs, ["2026-12-28T09:00:00", "2026-12-28T09:15:00"]);
//! assert_eq!(s.previous_before(from).unwrap().to_string(), "2026-12-25T17:45:00");
//! assert_eq!(
//!     s.describe(),
//!     "Every 15 minutes, between 09:00 and 17:59, Monday through Friday"
//! );
//! ```
//!
//! Days follow Vixie cron: when both day of month and day of week are restricted, a day
//! matches if either one matches. Times have no time zone; read them as UTC or as naive local
//! time.

mod describe;
mod error;
mod field;
mod schedule;
mod search;
mod time;

pub use error::Error;
pub use field::{parse_field, Field, Part};
pub use schedule::{is_valid, parse, shortcut, Schedule};
pub use search::SEARCH_YEARS;
pub use time::{
    civil_from_days, days_from_civil, days_in_month, is_leap_year, parse_time, weekday_of_days,
    Time, MAX_YEAR, MIN_YEAR,
};
