use crate::{Config, Result};
use serde::de::DeserializeOwned;
use serde_json::Value;

#[derive(Clone)]
pub struct RestClient {
    config: Config,
    http: reqwest::Client,
}

impl RestClient {
    pub fn new(config: Config) -> Self {
        let http = reqwest::Client::builder()
            .timeout(config.timeout)
            .build()
            .expect("valid reqwest client");
        Self { config, http }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub async fn get<T>(&self, path: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let url = self.config.rest_url.join(path.trim_start_matches('/'))?;
        Ok(self.http.get(url).send().await?.error_for_status()?.json().await?)
    }

    pub async fn post<T>(&self, path: &str, body: &Value) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let url = self.config.rest_url.join(path.trim_start_matches('/'))?;
        Ok(self
            .http
            .post(url)
            .json(body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?)
    }
}

