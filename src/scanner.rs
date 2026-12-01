use reqwest::Client;
use url::Url;

use crate::config::{DANGEROUS_CHARS, REQUEST_TIMEOUT, USER_AGENT};
use crate::output::{print_finding, print_unreachable};

/// Builds the shared HTTP client with the configured User-Agent.
pub fn build_client() -> Result<Client, reqwest::Error> {
    Client::builder().user_agent(USER_AGENT).build()
}

/// Returns a cloned URL with `suffix` appended to the first matching query parameter `param`.
/// Returns `None` if `param` is not present in the URL's query string.
pub(crate) fn append_param_suffix(url: &Url, param: &str, suffix: &str) -> Option<Url> {
    let mut new_url = url.clone();
    let mut found = false;

    let mut pairs: Vec<(String, String)> = new_url
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();

    for (k, v) in &mut pairs {
        if k == param {
            v.push_str(suffix);
            found = true;
            break;
        }
    }

    if !found {
        return None;
    }

    new_url.query_pairs_mut().clear().extend_pairs(pairs);
    Some(new_url)
}

/// Checks if any query parameter values are reflected in the HTML response body.
pub async fn check_reflected(
    client: &Client,
    url_str: &str,
) -> Result<Vec<String>, reqwest::Error> {
    let mut reflected_params = Vec::new();
    let Ok(url) = Url::parse(url_str) else {
        return Ok(reflected_params); // Skip invalid URLs silently
    };

    let Ok(response) = client
        .get(url.clone())
        .timeout(REQUEST_TIMEOUT)
        .send()
        .await
    else {
        print_unreachable(url_str);
        return Ok(reflected_params);
    };

    // Treat 5xx server errors as unreachable
    if response.status().is_server_error() {
        print_unreachable(url_str);
        return Ok(reflected_params);
    }

    // Skip redirects
    if response.status().is_redirection() {
        return Ok(reflected_params);
    }

    // Check if the response is HTML
    let content_type = response
        .headers()
        .get("Content-Type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if !content_type.contains("html") {
        return Ok(reflected_params);
    }

    let Ok(body) = response.text().await else {
        return Ok(reflected_params);
    };

    // Check reflection for each query parameter
    for (key, value) in url.query_pairs() {
        if body.contains(value.as_ref()) {
            reflected_params.push(key.into_owned());
        }
    }

    Ok(reflected_params)
}

/// Checks if appending a suffix to a query parameter value is reflected.
pub async fn check_append(
    client: &Client,
    url: &Url,
    param: &str,
    suffix: &str,
) -> Result<bool, reqwest::Error> {
    let Some(new_url) = append_param_suffix(url, param, suffix) else {
        return Ok(false);
    };

    let reflected = check_reflected(client, new_url.as_str()).await?;
    Ok(reflected.iter().any(|p| p == param))
}

/// Processes a single URL to find reflected and unfiltered parameters.
pub async fn process_url(client: &Client, url_str: String) {
    // 1. Check initial reflection
    let Ok(reflected_params) = check_reflected(client, &url_str).await else {
        return; // Errors already handled inside
    };

    if reflected_params.is_empty() {
        return;
    }

    let Ok(base_url) = Url::parse(&url_str) else {
        return;
    };

    // 2. Test each reflected parameter
    for param in reflected_params {
        // Verify the parameter is still reflected with a random suffix
        let is_reflected = match check_append(client, &base_url, &param, "test1234").await {
            Ok(res) => res,
            Err(_) => continue,
        };

        if !is_reflected {
            continue;
        }

        let mut unfiltered_chars = Vec::new();

        // 3. Check for dangerous characters
        for &ch in &DANGEROUS_CHARS {
            let suffix = format!("aprefix{}asuffix", ch);
            if matches!(
                check_append(client, &base_url, &param, &suffix).await,
                Ok(true)
            ) {
                unfiltered_chars.push(ch);
            }
        }

        // 4. Output if any dangerous chars were reflected
        if !unfiltered_chars.is_empty() {
            print_finding(&url_str, &param, &unfiltered_chars);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::append_param_suffix;
    use url::Url;

    #[test]
    fn appends_suffix_to_target_parameter() {
        let url = Url::parse("https://example.com/search?q=hello&page=1").unwrap();
        let updated = append_param_suffix(&url, "q", "test1234").unwrap();
        assert_eq!(
            updated.as_str(),
            "https://example.com/search?q=hellotest1234&page=1"
        );
    }

    #[test]
    fn returns_none_when_parameter_missing() {
        let url = Url::parse("https://example.com/search?q=hello").unwrap();
        assert!(append_param_suffix(&url, "missing", "test1234").is_none());
    }
}
