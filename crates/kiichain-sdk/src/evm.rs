use crate::{Config, Error, Result};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Clone)]
pub struct Evm {
    config: Config,
    http: reqwest::Client,
    id: Arc<AtomicU64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Log {
    pub address: String,
    pub topics: Vec<String>,
    pub data: String,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionRequest {
    pub from: Option<String>,
    pub to: Option<String>,
    pub gas: Option<String>,
    pub gas_price: Option<String>,
    pub value: Option<String>,
    pub data: Option<String>,
    pub nonce: Option<String>,
}

#[derive(Debug, Deserialize)]
struct JsonRpcResponse<T> {
    result: Option<T>,
    error: Option<JsonRpcError>,
}

#[derive(Debug, Deserialize)]
struct JsonRpcError {
    code: i64,
    message: String,
}

impl Evm {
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

    pub async fn call<T>(&self, method: &str, params: Vec<Value>) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let id = self.id.fetch_add(1, Ordering::Relaxed);
        let response: JsonRpcResponse<T> = self
            .http
            .post(self.config.evm_rpc_url.clone())
            .json(&json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": method,
                "params": params
            }))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        match (response.result, response.error) {
            (Some(result), _) => Ok(result),
            (_, Some(error)) => Err(Error::Rpc {
                code: error.code,
                message: error.message,
            }),
            _ => Err(Error::MissingField("result")),
        }
    }

    pub async fn chain_id(&self) -> Result<String> {
        self.call("eth_chainId", vec![]).await
    }

    pub async fn block_number(&self) -> Result<String> {
        self.call("eth_blockNumber", vec![]).await
    }

    pub async fn read_contract(&self, to: &str, data: &str, block: Option<&str>) -> Result<String> {
        self.call(
            "eth_call",
            vec![json!({ "to": to, "data": data }), json!(block.unwrap_or("latest"))],
        )
        .await
    }

    pub async fn send_raw_transaction(&self, signed_tx_hex: &str) -> Result<String> {
        self.call("eth_sendRawTransaction", vec![json!(signed_tx_hex)]).await
    }

    pub async fn logs(&self, filter: Value) -> Result<Vec<Log>> {
        self.call("eth_getLogs", vec![filter]).await
    }

    pub fn erc20(&self, address: impl Into<String>) -> Erc20 {
        Erc20 {
            evm: self.clone(),
            address: address.into(),
        }
    }
}

#[derive(Clone)]
pub struct Erc20 {
    evm: Evm,
    address: String,
}

impl Erc20 {
    pub async fn name(&self) -> Result<String> {
        self.call_string("0x06fdde03").await
    }

    pub async fn symbol(&self) -> Result<String> {
        self.call_string("0x95d89b41").await
    }

    pub async fn decimals(&self) -> Result<u8> {
        let raw = self.evm.read_contract(&self.address, "0x313ce567", None).await?;
        u8::from_str_radix(raw.trim_start_matches("0x").trim_start_matches('0'), 16)
            .map_err(|err| Error::Crypto(err.to_string()))
    }

    pub async fn balance_of(&self, owner: &str) -> Result<String> {
        let owner = owner.trim_start_matches("0x");
        let data = format!("0x70a08231{owner:0>64}");
        self.evm.read_contract(&self.address, &data, None).await
    }

    pub fn transfer_data(to: &str, amount_hex: &str) -> String {
        format!(
            "0xa9059cbb{:0>64}{:0>64}",
            to.trim_start_matches("0x"),
            amount_hex.trim_start_matches("0x")
        )
    }

    async fn call_string(&self, selector: &str) -> Result<String> {
        let raw = self.evm.read_contract(&self.address, selector, None).await?;
        Ok(decode_abi_string(&raw).unwrap_or(raw))
    }
}

pub fn decode_abi_string(raw: &str) -> Option<String> {
    let raw = raw.trim_start_matches("0x");
    if raw.len() < 128 {
        return None;
    }
    let len_hex = raw.get(64..128)?;
    let len = usize::from_str_radix(len_hex, 16).ok()?;
    let data = raw.get(128..128 + len * 2)?;
    let bytes = hex::decode(data).ok()?;
    String::from_utf8(bytes).ok()
}

