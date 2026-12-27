use std::fmt;

/// Why an expression or a time could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The expression is empty or only spaces.
    Empty,
    /// The expression does not have 5 fields (or 6 with seconds).
    FieldCount { input: String, count: usize },
    /// The expression starts with `@` but names no supported shortcut.
    UnknownShortcut { input: String, reason: String },
    /// One field could not be read. `field` names it, such as `"hour"`.
    BadField {
        field: &'static str,
        value: String,
        reason: String,
    },
    /// A time such as `--from` could not be read.
    BadTime { input: String, reason: String },
}

impl Error {
    /// A short, stable identifier for the error, used in JSON output.
    pub fn code(&self) -> &'static str {
        match self {
            Error::Empty => "empty",
            Error::FieldCount { .. } => "field_count",
            Error::UnknownShortcut { .. } => "unknown_shortcut",
            Error::BadField { .. } => "bad_field",
            Error::BadTime { .. } => "bad_time",
        }
    }

    /// The field the error is about, such as `"day of week"`, or `""` when it is not about one
    /// field.
    pub fn field(&self) -> &'static str {
        match self {
            Error::BadField { field, .. } => field,
            _ => "",
        }
    }

    /// A one-line message for people. The same text as the `Display` output.
    pub fn message(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Empty => f.write_str(
                "empty expression: give 5 fields (minute hour day-of-month month day-of-week) or a shortcut such as @daily",
            ),
            Error::FieldCount { input, count } => write!(
                f,
                "\"{input}\" has {count} field{}; expected 5 (minute hour day-of-month month day-of-week) or 6 with seconds first",
                if *count == 1 { "" } else { "s" }
            ),
            Error::UnknownShortcut { input, reason } => {
                write!(f, "unknown shortcut \"{input}\": {reason}")
            }
            Error::BadField {
                field,
                value,
                reason,
            } => write!(f, "bad {field} field \"{value}\": {reason}"),
            Error::BadTime { input, reason } => write!(f, "bad time \"{input}\": {reason}"),
        }
    }
}

impl std::error::Error for Error {}
