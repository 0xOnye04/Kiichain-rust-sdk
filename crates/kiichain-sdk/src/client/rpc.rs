use crate::{Config, Error, Result};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Clone)]
pub struct RpcClient {
    config: Config,
    http: reqwest::Client,
    id: Arc<AtomicU64>,
}

#[derive(Debug, Deserialize)]
struct RpcEnvelope<T> {
    result: Option<T>,
    error: Option<RpcError>,
}

#[derive(Debug, Deserialize)]
struct RpcError {
    code: i64,
    message: String,
}

#[derive(Debug, Deserialize)]
struct StatusResponse {
    sync_info: SyncInfo,
}

#[derive(Debug, Deserialize)]
struct SyncInfo {
    latest_block_height: String,
}

impl RpcClient {
    pub fn new(config: Config) -> Self {
        let http = reqwest::Client::builder()
            .timeout(config.timeout)
            .build()
            .expect("valid reqwest client");
        Self {
            config,
            http,
            id: Arc::new(AtomicU64::new(1)),
        }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub async fn call<T>(&self, method: &str, params: Value) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let id = self.id.fetch_add(1, Ordering::Relaxed);
        let body = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        });
        let envelope: RpcEnvelope<T> = self
            .http
            .post(self.config.rpc_url.clone())
            .json(&body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        match (envelope.result, envelope.error) {
            (Some(result), _) => Ok(result),
            (_, Some(error)) => Err(Error::Rpc {
                code: error.code,
                message: error.message,
            }),
            _ => Err(Error::MissingField("result")),
        }
    }

    pub async fn status<T>(&self) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.call("status", json!({})).await
    }

    pub async fn block_height(&self) -> Result<u64> {
        let status: StatusResponse = self.status().await?;
        status
            .sync_info
            .latest_block_height
            .parse()
            .map_err(|err| Error::Crypto(format!("invalid height: {err}")))
    }

    pub async fn abci_query<T>(&self, path: &str, data_hex: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.call(
            "abci_query",
            json!({
                "path": path,
                "data": data_hex,
                "prove": false
            }),
        )
        .await
    }

    pub async fn broadcast_tx_sync<T>(&self, tx_bytes_base64: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        self.call("broadcast_tx_sync", json!({ "tx": tx_bytes_base64 }))
            .await
    }
}
