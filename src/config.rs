use std::time::Duration;

/// Default User-Agent header used for outgoing HTTP requests.
pub const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/80.0.3987.100 Safari/537.36";

/// Characters tested for unfiltered reflection in query parameters.
pub const DANGEROUS_CHARS: [char; 12] =
    ['"', '<', '>', '$', '|', '(', ')', '`', ':', ';', '{', '}'];

/// Maximum number of concurrent URL scans.
pub const CONCURRENCY_LIMIT: usize = 50;

/// Per-request HTTP timeout.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
