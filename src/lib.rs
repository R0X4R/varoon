pub mod config;
pub mod input;
pub mod output;
pub mod scanner;

use futures::stream::{self, StreamExt};

use crate::config::CONCURRENCY_LIMIT;
use crate::scanner::{build_client, process_url};

/// Scans all provided URLs concurrently for reflected and unfiltered parameters.
/// Returns an error if building the HTTP client fails.
pub async fn run(urls: Vec<String>) -> Result<(), reqwest::Error> {
    let client = build_client()?;

    stream::iter(urls)
        .map(|url| {
            let client = client.clone();
            async move {
                process_url(&client, url).await;
            }
        })
        .buffer_unordered(CONCURRENCY_LIMIT)
        .collect::<Vec<()>>()
        .await;

    Ok(())
}
