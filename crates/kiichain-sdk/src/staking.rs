use crate::client::rest::RestClient;
use crate::types::Coin;
use crate::Result;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Clone)]
pub struct Staking {
    rest: RestClient,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Validator {
    pub operator_address: String,
    pub consensus_pubkey: Option<serde_json::Value>,
    pub jailed: bool,
    pub status: String,
    pub tokens: String,
    pub delegator_shares: String,
    pub description: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatorsResponse {
    pub validators: Vec<Validator>,
    pub pagination: Option<serde_json::Value>,
}

impl Staking {
    pub fn new(rest: RestClient) -> Self {
        Self { rest }
    }

    pub async fn validators(&self) -> Result<Vec<Validator>> {
        let response: ValidatorsResponse = self.rest.get("/cosmos/staking/v1beta1/validators").await?;
        Ok(response.validators)
    }

    pub fn delegate_msg(delegator: impl Into<String>, validator: impl Into<String>, amount: Coin) -> serde_json::Value {
        json!({
            "@type": "/cosmos.staking.v1beta1.MsgDelegate",
            "delegator_address": delegator.into(),
            "validator_address": validator.into(),
            "amount": amount
        })
    }

    pub fn undelegate_msg(delegator: impl Into<String>, validator: impl Into<String>, amount: Coin) -> serde_json::Value {
        json!({
            "@type": "/cosmos.staking.v1beta1.MsgUndelegate",
            "delegator_address": delegator.into(),
            "validator_address": validator.into(),
            "amount": amount
        })
    }

    pub fn redelegate_msg(
        delegator: impl Into<String>,
        src_validator: impl Into<String>,
        dst_validator: impl Into<String>,
        amount: Coin,
    ) -> serde_json::Value {
        json!({
            "@type": "/cosmos.staking.v1beta1.MsgBeginRedelegate",
            "delegator_address": delegator.into(),
            "validator_src_address": src_validator.into(),
            "validator_dst_address": dst_validator.into(),
            "amount": amount
        })
    }

    pub fn withdraw_rewards_msg(delegator: impl Into<String>, validator: impl Into<String>) -> serde_json::Value {
        json!({
            "@type": "/cosmos.distribution.v1beta1.MsgWithdrawDelegatorReward",
            "delegator_address": delegator.into(),
            "validator_address": validator.into()
        })
    }
}

