use varoon::input::read_urls_from_stdin;

#[tokio::main]
async fn main() {
    let urls = read_urls_from_stdin();

    if urls.is_empty() {
        println!("No URLs to process. Please provide URLs via stdin or pipe them into varoon.");
        return;
    }

    varoon::run(urls)
        .await
        .expect("Failed to build HTTP client");
}
