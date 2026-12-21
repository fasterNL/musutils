use std::fmt;

use crate::color::v2::{Colors, color_str, color_supported};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Status {
    Ok,
    Err,
    Inf,
    Warn,
    Task,
    Note,
    Quote,
    No,
    Yes,
    Question,
    Option,
    Select,
    Status,
}

impl Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Status::Ok => "!Ok",
            Status::Err => "!Err",
            Status::Inf => ":Info",
            Status::Warn => "!Warn",
            Status::Task => ":Task",
            Status::Note => ":!Note",
            Status::Quote => ":>Quote",
            Status::No => "!No",
            Status::Yes => "!Yes",
            Status::Question => "?Question",
            Status::Option => ":?Option",
            Status::Select => ":?Select",
            Status::Status => ":Status",
        }
    }

    pub fn as_plain_str(&self) -> &'static str {
        self.as_str()
    }

    pub fn as_colored_str(&self) -> String {
        let text = self.as_str();
        match self {
            Status::Ok | Status::Yes => color_str(text, Colors::Lime),
            Status::Err | Status::No => color_str(text, Colors::Rose),
            Status::Warn => color_str(text, Colors::Orange),
            Status::Inf | Status::Status | Status::Task => color_str(text, Colors::Gold),
            Status::Note | Status::Select | Status::Option => color_str(text, Colors::Yellow),
            Status::Quote => color_str(text, Colors::Gray),
            Status::Question => color_str(text, Colors::Purple),
        }
    }

    pub fn for_stderr(&self) -> String {
        if crate::color::v2::color_supported_stderr() {
            self.as_colored_str()
        } else {
            self.to_string()
        }
    }
    pub fn as_auto_colored_str(&self) -> String {
        if color_supported() {
            self.as_colored_str()
        } else {
            self.as_plain_str().to_string()
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_str() {
        assert_eq!(Status::Ok.as_str(), "!Ok");
        assert_eq!(Status::Warn.as_str(), "!Warn");
    }

    #[test]
    fn status_colored_contains_text() {
        let s = Status::Err.as_colored_str();
        assert!(s.contains("!Err"));
        assert!(s.starts_with('\x1b'));
    }
}
