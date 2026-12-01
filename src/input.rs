use std::io::{self, BufRead};

/// Reads non-empty, trimmed URLs line by line from any buffered reader.
pub fn read_urls<R: BufRead>(reader: R) -> Vec<String> {
    reader
        .lines()
        .map_while(Result::ok)
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect()
}

/// Reads non-empty, trimmed URLs from standard input.
pub fn read_urls_from_stdin() -> Vec<String> {
    let stdin = io::stdin();
    read_urls(stdin.lock())
}

#[cfg(test)]
mod tests {
    use super::read_urls;
    use std::io::Cursor;

    #[test]
    fn trims_and_skips_empty_lines() {
        let input = Cursor::new("  https://example.com/?a=1 \n\n   \nhttps://test.local/?b=2\r\n");
        let urls = read_urls(input);
        assert_eq!(
            urls,
            vec!["https://example.com/?a=1", "https://test.local/?b=2"]
        );
    }
}
