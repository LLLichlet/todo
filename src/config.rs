use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Format {
    Legacy,
    Markdown,
}

impl Format {
    pub fn from_str(s: &str) -> Self {
        match s.trim() {
            "markdown" | "md" => Format::Markdown,
            _ => Format::Legacy,
        }
    }
}

pub fn init() -> Format {
    let home = std::env::var("HOME").unwrap();
    let format_file = PathBuf::from(format!("{}/.config/todo/format", home));

    fs::read_to_string(&format_file)
        .map(|s| Format::from_str(&s))
        .unwrap_or(Format::Legacy)
}

pub fn parse_line(line: &str) -> Option<(bool, &str)> {
    if let Some(t) = line.strip_prefix("[ ] ") {
        Some((false, t))
    } else if let Some(t) = line.strip_prefix("[*] ") {
        Some((true, t))
    } else if let Some(t) = line.strip_prefix("- [ ] ") {
        Some((false, t))
    } else if let Some(t) = line.strip_prefix("- [x] ").or_else(|| line.strip_prefix("- [X] ")) {
        Some((true, t))
    } else {
        None
    }
}

pub fn format_line(done: bool, text: &str, format: Format) -> String {
    match format {
        Format::Legacy => {
            let s = if done { "[*]" } else { "[ ]" };
            format!("{} {}\n", s, text)
        }
        Format::Markdown => {
            let s = if done { "- [x]" } else { "- [ ]" };
            format!("{} {}\n", s, text)
        }
    }
}