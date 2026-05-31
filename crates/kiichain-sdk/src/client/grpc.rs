use crate::{Config, Error, Result};
use serde::de::DeserializeOwned;

#[derive(Clone)]
pub struct GrpcClient {
    config: Config,
}

impl GrpcClient {
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub async fn unary<T>(&self, _service: &str, _method: &str, _body: Vec<u8>) -> Result<T>
    where
        T: DeserializeOwned,
    {
        Err(Error::Unsupported(
            "raw grpc transport is a typed extension point; use REST/RPC today or add generated protobuf clients",
        ))
    }
}

