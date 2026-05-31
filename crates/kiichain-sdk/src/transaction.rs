use crate::account::Wallet;
use crate::client::{rest::RestClient, rpc::RpcClient};
use crate::types::{BroadcastMode, Fee, TxHash};
use crate::{Config, Result};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Clone)]
pub struct Transactions {
    config: Config,
    rest: RestClient,
    rpc: RpcClient,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TxBuilder {
    pub chain_id: String,
    pub account_number: u64,
    pub sequence: u64,
    pub fee: Fee,
    pub memo: String,
    pub messages: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedTx {
    pub body: serde_json::Value,
    pub auth_info: serde_json::Value,
    pub signatures: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BroadcastResponse {
    pub tx_response: serde_json::Value,
}

impl Transactions {
    pub fn new(config: Config, rest: RestClient, rpc: RpcClient) -> Self {
        Self { config, rest, rpc }
    }

    pub fn builder(&self) -> TxBuilder {
        TxBuilder {
            chain_id: self.config.chain_id.clone(),
            account_number: 0,
            sequence: 0,
            fee: Fee::new(vec![], 200_000),
            memo: String::new(),
            messages: vec![],
        }
    }

    pub async fn simulate(&self, tx: &SignedTx) -> Result<serde_json::Value> {
        self.rest
            .post("/cosmos/tx/v1beta1/simulate", &json!({ "tx": tx }))
            .await
    }

    pub async fn estimate_gas(&self, tx: &SignedTx, multiplier: f64) -> Result<u64> {
        let value = self.simulate(tx).await?;
        let used = value
            .pointer("/gas_info/gas_used")
            .and_then(|value| value.as_str().or_else(|| value.as_u64().map(|_| "")))
            .and_then(|value| value.parse::<u64>().ok())
            .or_else(|| value.pointer("/gas_info/gas_used").and_then(|value| value.as_u64()))
            .unwrap_or(0);
        Ok((used as f64 * multiplier).ceil() as u64)
    }

    pub async fn broadcast(&self, tx: &SignedTx, mode: BroadcastMode) -> Result<BroadcastResponse> {
        let mode = match mode {
            BroadcastMode::Async => "BROADCAST_MODE_ASYNC",
            BroadcastMode::Sync => "BROADCAST_MODE_SYNC",
            BroadcastMode::Block => "BROADCAST_MODE_BLOCK",
        };
        self.rest
            .post(
                "/cosmos/tx/v1beta1/txs",
                &json!({
                    "tx_bytes": base64::engine::general_purpose::STANDARD.encode(serde_json::to_vec(tx)?),
                    "mode": mode
                }),
            )
            .await
    }

    pub async fn broadcast_sync_rpc(&self, tx: &SignedTx) -> Result<serde_json::Value> {
        let tx_bytes = base64::engine::general_purpose::STANDARD.encode(serde_json::to_vec(tx)?);
        self.rpc.broadcast_tx_sync(&tx_bytes).await
    }
}

impl TxBuilder {
    pub fn account_number(mut self, account_number: u64) -> Self {
        self.account_number = account_number;
        self
    }

    pub fn sequence(mut self, sequence: u64) -> Self {
        self.sequence = sequence;
        self
    }

    pub fn fee(mut self, fee: Fee) -> Self {
        self.fee = fee;
        self
    }

    pub fn memo(mut self, memo: impl Into<String>) -> Self {
        self.memo = memo.into();
        self
    }

    pub fn message(mut self, message: serde_json::Value) -> Self {
        self.messages.push(message);
        self
    }

    pub fn sign(self, wallet: &Wallet) -> Result<SignedTx> {
        let sign_doc = json!({
            "chain_id": self.chain_id,
            "account_number": self.account_number.to_string(),
            "sequence": self.sequence.to_string(),
            "fee": self.fee,
            "memo": self.memo,
            "msgs": self.messages
        });
        let sign_bytes = serde_json::to_vec(&sign_doc)?;
        let signature = base64::engine::general_purpose::STANDARD.encode(wallet.sign(&sign_bytes));
        Ok(SignedTx {
            body: json!({ "messages": sign_doc["msgs"], "memo": sign_doc["memo"] }),
            auth_info: json!({
                "signer_infos": [{
                    "public_key": {
                        "@type": "/cosmos.crypto.secp256k1.PubKey",
                        "key": base64::engine::general_purpose::STANDARD.encode(wallet.public_key_compressed())
                    },
                    "mode_info": { "single": { "mode": "SIGN_MODE_DIRECT" } },
                    "sequence": sign_doc["sequence"]
                }],
                "fee": sign_doc["fee"]
            }),
            signatures: vec![signature],
        })
    }

    pub fn unsigned_hash(&self) -> Result<TxHash> {
        use sha2::{Digest, Sha256};
        Ok(TxHash(hex::encode(Sha256::digest(serde_json::to_vec(self)?))))
    }
}

