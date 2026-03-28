pub mod food;
pub mod search;

use crate::error::FdcError;
use reqwest::Client;
use std::time::{Duration, Instant};
use tokio::time::sleep;

pub const BASE_URL: &str = "https://api.nal.usda.gov/fdc/v1";

pub struct FdcClient {
    client: Client,
    api_key: String,
    last_request: std::sync::Mutex<Option<Instant>>,
}

impl FdcClient {
    pub fn new(api_key: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to build HTTP client");

        Self {
            client,
            api_key,
            last_request: std::sync::Mutex::new(None),
        }
    }

    async fn rate_limit(&self) {
        let min_interval = Duration::from_secs(1);
        let wait = {
            let mut last = self.last_request.lock().unwrap();
            let now = Instant::now();
            match *last {
                Some(t) => {
                    let elapsed = now.duration_since(t);
                    if elapsed < min_interval {
                        *last = Some(t + min_interval);
                        Some(min_interval - elapsed)
                    } else {
                        *last = Some(now);
                        None
                    }
                }
                None => {
                    *last = Some(now);
                    None
                }
            }
        };
        if let Some(wait) = wait {
            sleep(wait).await;
        }
    }

    pub async fn get(&self, path: &str, params: &[(&str, &str)]) -> Result<String, FdcError> {
        let url = format!("{}{}", BASE_URL, path);
        let mut all_params: Vec<(&str, &str)> = vec![("api_key", &self.api_key)];
        all_params.extend_from_slice(params);

        let mut rate_retries = 0u32;
        let mut server_retries = 0u32;

        loop {
            self.rate_limit().await;
            tracing::debug!("GET {}", url);

            let response = self.client.get(&url).query(&all_params).send().await?;
            let status = response.status();

            if status.is_success() {
                return Ok(response.text().await?);
            }

            if status.as_u16() == 429 && rate_retries < 3 {
                rate_retries += 1;
                tracing::warn!(
                    "Rate limited, retrying in {}s ({}/3)",
                    rate_retries * 2,
                    rate_retries
                );
                sleep(Duration::from_secs(u64::from(rate_retries) * 2)).await;
                continue;
            }

            if status.is_server_error() && server_retries < 1 {
                server_retries += 1;
                tracing::warn!("Server error {}, retrying in 2s", status);
                sleep(Duration::from_secs(2)).await;
                continue;
            }

            if status.as_u16() == 429 {
                return Err(FdcError::RateLimited);
            }
            if status.as_u16() == 404 {
                return Err(FdcError::Api(format!("Not found (404): {}", url)));
            }

            let body = response.text().await.unwrap_or_default();
            return Err(FdcError::Api(format!("HTTP {}: {}", status, body)));
        }
    }

    pub async fn post_json(
        &self,
        path: &str,
        body: &serde_json::Value,
    ) -> Result<String, FdcError> {
        let url = format!("{}{}?api_key={}", BASE_URL, path, self.api_key);

        let mut rate_retries = 0u32;
        let mut server_retries = 0u32;

        loop {
            self.rate_limit().await;
            tracing::debug!("POST {}", path);

            let response = self.client.post(&url).json(body).send().await?;
            let status = response.status();

            if status.is_success() {
                return Ok(response.text().await?);
            }

            if status.as_u16() == 429 && rate_retries < 3 {
                rate_retries += 1;
                sleep(Duration::from_secs(u64::from(rate_retries) * 2)).await;
                continue;
            }

            if status.is_server_error() && server_retries < 1 {
                server_retries += 1;
                sleep(Duration::from_secs(2)).await;
                continue;
            }

            if status.as_u16() == 429 {
                return Err(FdcError::RateLimited);
            }

            let body_text = response.text().await.unwrap_or_default();
            return Err(FdcError::Api(format!("HTTP {}: {}", status, body_text)));
        }
    }
}
