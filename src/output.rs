use std::io::{self, IsTerminal};

const RED: &str = "\x1b[31m";
const RESET: &str = "\x1b[0m";

/// Prints an unreachable-link message, coloring only "Unreachable Link" red on a terminal.
pub fn print_unreachable(url: &str) {
    if io::stdout().is_terminal() {
        println!("[{}UNREACHABLE LINK{}] {}", RED, RESET, url);
    } else {
        println!("[UNREACHABLE LINK] {}", url);
    }
}

/// Formats a finding line for a URL parameter with unfiltered characters.
pub fn format_finding(url_str: &str, param: &str, unfiltered_chars: &[char]) -> String {
    let chars_str = unfiltered_chars
        .iter()
        .map(char::to_string)
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "URL: {} PARAM: [ {} ] UNFILTERED: [ {} ]",
        url_str, param, chars_str
    )
}

/// Prints a finding for a URL parameter with unfiltered characters.
pub fn print_finding(url_str: &str, param: &str, unfiltered_chars: &[char]) {
    println!("{}", format_finding(url_str, param, unfiltered_chars));
}

#[cfg(test)]
mod tests {
    use super::format_finding;

    #[test]
    fn formats_finding_line() {
        let line = format_finding("https://example.com/?q=1", "q", &['"', '<', '>']);
        assert_eq!(
            line,
            "URL: https://example.com/?q=1 PARAM: [ q ] UNFILTERED: [ \" < > ]"
        );
    }
}
