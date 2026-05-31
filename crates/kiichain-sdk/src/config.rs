use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Network {
    Mainnet,
    Testnet,
    Local,
    Custom,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub network: Network,
    pub chain_id: String,
    pub bech32_prefix: String,
    pub rpc_url: Url,
    pub rest_url: Url,
    pub grpc_url: Url,
    pub websocket_url: Url,
    pub evm_rpc_url: Url,
    pub timeout: Duration,
}

impl Config {
    pub fn builder() -> ConfigBuilder {
        ConfigBuilder::default()
    }

    pub fn testnet() -> Result<Self> {
        Self::builder()
            .network(Network::Testnet)
            .chain_id("oro_1336-1")
            .bech32_prefix("kii")
            .rpc_url("https://rpc.uno.sentry.testnet.v3.kiivalidator.com")?
            .rest_url("https://lcd.uno.sentry.testnet.v3.kiivalidator.com")?
            .grpc_url("https://grpc.uno.sentry.testnet.v3.kiivalidator.com")?
            .websocket_url("wss://rpc.uno.sentry.testnet.v3.kiivalidator.com/websocket")?
            .evm_rpc_url("https://json-rpc.uno.sentry.testnet.v3.kiivalidator.com")?
            .build()
    }

    pub fn local() -> Result<Self> {
        Self::builder()
            .network(Network::Local)
            .chain_id("kiichain-local")
            .bech32_prefix("kii")
            .rpc_url("http://127.0.0.1:26657")?
            .rest_url("http://127.0.0.1:1317")?
            .grpc_url("http://127.0.0.1:9090")?
            .websocket_url("ws://127.0.0.1:26657/websocket")?
            .evm_rpc_url("http://127.0.0.1:8545")?
            .build()
    }
}

#[derive(Debug, Clone)]
pub struct ConfigBuilder {
    network: Network,
    chain_id: Option<String>,
    bech32_prefix: Option<String>,
    rpc_url: Option<Url>,
    rest_url: Option<Url>,
    grpc_url: Option<Url>,
    websocket_url: Option<Url>,
    evm_rpc_url: Option<Url>,
    timeout: Duration,
}

impl Default for ConfigBuilder {
    fn default() -> Self {
        Self {
            network: Network::Custom,
            chain_id: None,
            bech32_prefix: None,
            rpc_url: None,
            rest_url: None,
            grpc_url: None,
            websocket_url: None,
            evm_rpc_url: None,
            timeout: Duration::from_secs(30),
        }
    }
}

impl ConfigBuilder {
    pub fn network(mut self, network: Network) -> Self {
        self.network = network;
        self
    }

    pub fn chain_id(mut self, chain_id: impl Into<String>) -> Self {
        self.chain_id = Some(chain_id.into());
        self
    }

    pub fn bech32_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.bech32_prefix = Some(prefix.into());
        self
    }

    pub fn rpc_url(mut self, url: impl AsRef<str>) -> Result<Self> {
        self.rpc_url = Some(Url::parse(url.as_ref())?);
        Ok(self)
    }

    pub fn rest_url(mut self, url: impl AsRef<str>) -> Result<Self> {
        self.rest_url = Some(Url::parse(url.as_ref())?);
        Ok(self)
    }

    pub fn grpc_url(mut self, url: impl AsRef<str>) -> Result<Self> {
        self.grpc_url = Some(Url::parse(url.as_ref())?);
        Ok(self)
    }

    pub fn websocket_url(mut self, url: impl AsRef<str>) -> Result<Self> {
        self.websocket_url = Some(Url::parse(url.as_ref())?);
        Ok(self)
    }

    pub fn evm_rpc_url(mut self, url: impl AsRef<str>) -> Result<Self> {
        self.evm_rpc_url = Some(Url::parse(url.as_ref())?);
        Ok(self)
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn build(self) -> Result<Config> {
        Ok(Config {
            network: self.network,
            chain_id: self.chain_id.ok_or(Error::MissingField("chain_id"))?,
            bech32_prefix: self
                .bech32_prefix
                .ok_or(Error::MissingField("bech32_prefix"))?,
            rpc_url: self.rpc_url.ok_or(Error::MissingField("rpc_url"))?,
            rest_url: self.rest_url.ok_or(Error::MissingField("rest_url"))?,
            grpc_url: self.grpc_url.ok_or(Error::MissingField("grpc_url"))?,
            websocket_url: self.websocket_url.ok_or(Error::MissingField("websocket_url"))?,
            evm_rpc_url: self.evm_rpc_url.ok_or(Error::MissingField("evm_rpc_url"))?,
            timeout: self.timeout,
        })
    }
}
