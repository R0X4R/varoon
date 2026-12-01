use std::io::{self, BufRead};

/// Reads non-empty, trimmed URLs line by line from any buffered reader.
///
/// # Errors
///
/// Returns an `io::Error` if reading from `reader` fails.
pub fn read_urls<R: BufRead>(reader: R) -> io::Result<Vec<String>> {
    let mut urls = Vec::new();
    for line in reader.lines() {
        let trimmed = line?.trim().to_string();
        if !trimmed.is_empty() {
            urls.push(trimmed);
        }
    }
    Ok(urls)
}

/// Reads non-empty, trimmed URLs from standard input.
///
/// # Errors
///
/// Returns an `io::Error` if reading from standard input fails.
pub fn read_urls_from_stdin() -> io::Result<Vec<String>> {
    let stdin = io::stdin();
    read_urls(stdin.lock())
}

#[cfg(test)]
mod tests {
    use super::read_urls;
    use std::io::{self, BufRead, Cursor, Read};

    struct FailingReader;

    impl Read for FailingReader {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::BrokenPipe, "read failed"))
        }
    }

    impl BufRead for FailingReader {
        fn fill_buf(&mut self) -> io::Result<&[u8]> {
            Err(io::Error::new(io::ErrorKind::BrokenPipe, "read failed"))
        }

        fn consume(&mut self, _amt: usize) {}
    }

    #[test]
    fn trims_and_skips_empty_lines() {
        let input = Cursor::new("  https://example.com/?a=1 \n\n   \nhttps://test.local/?b=2\r\n");
        let urls = read_urls(input).unwrap();
        assert_eq!(
            urls,
            vec!["https://example.com/?a=1", "https://test.local/?b=2"]
        );
    }

    #[test]
    fn propagates_read_errors() {
        let err = read_urls(FailingReader).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::BrokenPipe);
    }
}
