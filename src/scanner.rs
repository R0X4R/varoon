use reqwest::Client;
use url::Url;

use crate::config::{DANGEROUS_CHARS, REQUEST_TIMEOUT, USER_AGENT};
use crate::output::{print_finding, print_unreachable};

/// Builds the shared HTTP client with the configured User-Agent and cookie store.
pub fn build_client() -> Result<Client, reqwest::Error> {
    Client::builder()
        .user_agent(USER_AGENT)
        .cookie_store(true)
        .build()
}

/// Returns a cloned URL with `suffix` appended to the first matching query parameter `param`,
/// along with the modified pair index and its complete new value.
/// Returns `None` if `param` is not present in the URL's query string.
pub(crate) fn append_param_suffix(
    url: &Url,
    param: &str,
    suffix: &str,
) -> Option<(Url, usize, String)> {
    let mut new_url = url.clone();
    let mut modified = None;

    let mut pairs: Vec<(String, String)> = new_url
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();

    for (idx, (k, v)) in pairs.iter_mut().enumerate() {
        if k == param {
            v.push_str(suffix);
            modified = Some((idx, v.clone()));
            break;
        }
    }

    let (modified_idx, modified_value) = modified?;
    new_url.query_pairs_mut().clear().extend_pairs(pairs);
    Some((new_url, modified_idx, modified_value))
}

async fn fetch_html_body(
    client: &Client,
    url: &Url,
    url_str: &str,
) -> Result<Option<String>, reqwest::Error> {
    let Ok(response) = client
        .get(url.clone())
        .timeout(REQUEST_TIMEOUT)
        .send()
        .await
    else {
        print_unreachable(url_str);
        return Ok(None);
    };

    // Treat 5xx server errors as unreachable
    if response.status().is_server_error() {
        print_unreachable(url_str);
        return Ok(None);
    }

    // Skip redirects if redirect limit is not followed or response is still 3xx
    if response.status().is_redirection() {
        return Ok(None);
    }

    // Check if the response is HTML
    let content_type = response
        .headers()
        .get("Content-Type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if !content_type.contains("html") {
        return Ok(None);
    }

    let Ok(body) = response.text().await else {
        return Ok(None);
    };

    Ok(Some(body))
}

pub(crate) fn match_reflected_params(
    url: &Url,
    body: &str,
    target: Option<(usize, &str)>,
) -> Vec<String> {
    if let Some((target_idx, expected_value)) = target {
        return url
            .query_pairs()
            .enumerate()
            .find(|(idx, _)| *idx == target_idx)
            .filter(|(_, (_, value))| {
                value.as_ref() == expected_value && body.contains(expected_value)
            })
            .map(|(_, (key, _))| vec![key.into_owned()])
            .unwrap_or_default();
    }

    url.query_pairs()
        .filter(|(_, value)| body.contains(value.as_ref()))
        .map(|(key, _)| key.into_owned())
        .collect()
}

/// Checks if any query parameter values are reflected in the HTML response body.
pub async fn check_reflected(
    client: &Client,
    url_str: &str,
) -> Result<Vec<String>, reqwest::Error> {
    let Ok(url) = Url::parse(url_str) else {
        return Ok(Vec::new()); // Skip invalid URLs silently
    };

    let Some(body) = fetch_html_body(client, &url, url_str).await? else {
        return Ok(Vec::new());
    };

    Ok(match_reflected_params(&url, &body, None))
}

/// Checks if appending a suffix to a query parameter value is reflected.
pub async fn check_append(
    client: &Client,
    url: &Url,
    param: &str,
    suffix: &str,
) -> Result<bool, reqwest::Error> {
    let Some((new_url, modified_idx, expected_value)) = append_param_suffix(url, param, suffix)
    else {
        return Ok(false);
    };

    let Some(body) = fetch_html_body(client, &new_url, new_url.as_str()).await? else {
        return Ok(false);
    };

    Ok(!match_reflected_params(&new_url, &body, Some((modified_idx, &expected_value))).is_empty())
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
    use super::{append_param_suffix, match_reflected_params};
    use url::Url;

    #[test]
    fn appends_suffix_to_target_parameter() {
        let url = Url::parse("https://example.com/search?q=hello&page=1").unwrap();
        let (updated, idx, value) = append_param_suffix(&url, "q", "test1234").unwrap();
        assert_eq!(
            updated.as_str(),
            "https://example.com/search?q=hellotest1234&page=1"
        );
        assert_eq!(idx, 0);
        assert_eq!(value, "hellotest1234");
    }

    #[test]
    fn returns_none_when_parameter_missing() {
        let url = Url::parse("https://example.com/search?q=hello").unwrap();
        assert!(append_param_suffix(&url, "missing", "test1234").is_none());
    }

    #[test]
    fn matches_modified_occurrence_and_rejects_unchanged_duplicate() {
        let base = Url::parse("https://example.com/search?q=foo&q=bar").unwrap();
        let (updated, idx, expected) = append_param_suffix(&base, "q", "test1234").unwrap();

        let body_with_modified = "<html><body>footest1234</body></html>";
        assert_eq!(
            match_reflected_params(&updated, body_with_modified, Some((idx, &expected))),
            vec!["q"]
        );

        let body_with_only_duplicate = "<html><body>bar</body></html>";
        assert!(
            match_reflected_params(&updated, body_with_only_duplicate, Some((idx, &expected)))
                .is_empty()
        );
    }
}
