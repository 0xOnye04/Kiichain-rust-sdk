use crate::client::rest::RestClient;
use crate::types::Coin;
use crate::Result;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Clone)]
pub struct Bank {
    rest: RestClient,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalancesResponse {
    pub balances: Vec<Coin>,
    pub pagination: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendMsg {
    pub from_address: String,
    pub to_address: String,
    pub amount: Vec<Coin>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiSendInput {
    pub address: String,
    pub coins: Vec<Coin>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiSendOutput {
    pub address: String,
    pub coins: Vec<Coin>,
}

impl Bank {
    pub fn new(rest: RestClient) -> Self {
        Self { rest }
    }

    pub async fn balances(&self, address: &str) -> Result<Vec<Coin>> {
        let response: BalancesResponse = self
            .rest
            .get(&format!("/cosmos/bank/v1beta1/balances/{address}"))
            .await?;
        Ok(response.balances)
    }

    pub async fn balance(&self, address: &str, denom: &str) -> Result<Coin> {
        #[derive(Deserialize)]
        struct BalanceResponse {
            balance: Coin,
        }
        let response: BalanceResponse = self
            .rest
            .get(&format!("/cosmos/bank/v1beta1/balances/{address}/by_denom?denom={denom}"))
            .await?;
        Ok(response.balance)
    }

    pub fn send_msg(from: impl Into<String>, to: impl Into<String>, amount: Vec<Coin>) -> serde_json::Value {
        json!({
            "@type": "/cosmos.bank.v1beta1.MsgSend",
            "from_address": from.into(),
            "to_address": to.into(),
            "amount": amount
        })
    }

    pub fn multi_send_msg(inputs: Vec<MultiSendInput>, outputs: Vec<MultiSendOutput>) -> serde_json::Value {
        json!({
            "@type": "/cosmos.bank.v1beta1.MsgMultiSend",
            "inputs": inputs,
            "outputs": outputs
        })
    }

    pub async fn transaction_history(&self, address: &str, limit: u64) -> Result<serde_json::Value> {
        let query = format!("message.sender='{address}' OR transfer.recipient='{address}'");
        self.rest
            .get(&format!("/cosmos/tx/v1beta1/txs?events={query}&pagination.limit={limit}"))
            .await
    }
}

