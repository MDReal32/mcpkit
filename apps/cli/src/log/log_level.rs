/// How serious a log line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Warn,
}

impl LogLevel {
    /// The label printed in the log, five characters wide.
    pub fn label(self) -> &'static str {
        match self {
            Self::Info => "INFO ",
            Self::Warn => "WARN ",
        }
    }

    /// The ANSI color code of the label.
    pub fn color(self) -> &'static str {
        match self {
            Self::Info => "32",
            Self::Warn => "33",
        }
    }
}
