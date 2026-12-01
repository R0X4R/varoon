use std::process::ExitCode;
use varoon::input::read_urls_from_stdin;

#[tokio::main]
async fn main() -> ExitCode {
    let urls = match read_urls_from_stdin() {
        Ok(urls) => urls,
        Err(err) => {
            eprintln!("Failed to read URLs from stdin: {}", err);
            return ExitCode::FAILURE;
        }
    };

    if urls.is_empty() {
        println!("No URLs to process. Please provide URLs via stdin or pipe them into varoon.");
        return ExitCode::SUCCESS;
    }

    if let Err(err) = varoon::run(urls).await {
        eprintln!("Failed to build HTTP client: {}", err);
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
