use thiserror::Error;
use url::Url;

#[derive(Debug, Clone, Error)]
pub enum FetchError {
    #[error("Network error: {0}")]
    Network(String),
    #[error("Invalid response: {0}")]
    InvalidResponse(String),
    #[error("Timeout")]
    Timeout,
}

pub async fn fetch_url(url: Url) -> Result<String, FetchError> {
    let client = reqwest::Client::builder()
        .user_agent("MyBrowser/0.1")
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| FetchError::Network(e.to_string()))?;

    let response = client
        .get(url.as_str())
        .send()
        .await
        .map_err(|e| {
            if e.is_timeout() {
                FetchError::Timeout
            } else {
                FetchError::Network(e.to_string())
            }
        })?;

    let status = response.status();
    if !status.is_success() {
        return Err(FetchError::InvalidResponse(format!(
            "HTTP {} {}",
            status.as_u16(),
            status.canonical_reason().unwrap_or("Unknown")
        )));
    }

    let body = response
        .text()
        .await
        .map_err(|e| FetchError::InvalidResponse(e.to_string()))?;

    Ok(body)
}
