use crate::client::rest::RestClient;
use crate::Result;
use serde::{Deserialize, Serialize};

#[derive(Clone)]
pub struct Auth {
    rest: RestClient,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountResponse {
    pub account: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountInfo {
    pub address: String,
    pub account_number: u64,
    pub sequence: u64,
}

impl Auth {
    pub fn new(rest: RestClient) -> Self {
        Self { rest }
    }

    pub async fn account(&self, address: &str) -> Result<AccountResponse> {
        self.rest
            .get(&format!("/cosmos/auth/v1beta1/accounts/{address}"))
            .await
    }

    pub async fn account_info(&self, address: &str) -> Result<AccountInfo> {
        let response = self.account(address).await?;
        let account = response.account;
        let account_number = find_u64(&account, "account_number").unwrap_or_default();
        let sequence = find_u64(&account, "sequence").unwrap_or_default();
        Ok(AccountInfo {
            address: address.to_string(),
            account_number,
            sequence,
        })
    }

    pub async fn account_number(&self, address: &str) -> Result<u64> {
        Ok(self.account_info(address).await?.account_number)
    }

    pub async fn sequence(&self, address: &str) -> Result<u64> {
        Ok(self.account_info(address).await?.sequence)
    }
}

fn find_u64(value: &serde_json::Value, key: &str) -> Option<u64> {
    match value {
        serde_json::Value::Object(map) => map.get(key).and_then(parse_u64).or_else(|| {
            map.values()
                .find_map(|child| find_u64(child, key))
        }),
        serde_json::Value::Array(items) => items.iter().find_map(|child| find_u64(child, key)),
        _ => None,
    }
}

fn parse_u64(value: &serde_json::Value) -> Option<u64> {
    value
        .as_u64()
        .or_else(|| value.as_str().and_then(|value| value.parse().ok()))
}

