pub mod grpc;
pub mod rest;
pub mod rpc;
pub mod websocket;

use crate::{
    auth::Auth,
    bank::Bank,
    config::Config,
    evm::Evm,
    governance::Governance,
    staking::Staking,
    transaction::Transactions,
};

#[derive(Clone)]
pub struct Client {
    config: Config,
    rpc: rpc::RpcClient,
    rest: rest::RestClient,
    grpc: grpc::GrpcClient,
    websocket: websocket::WebSocketClient,
    evm: Evm,
}

impl Client {
    pub fn new(config: Config) -> Self {
        let rpc = rpc::RpcClient::new(config.clone());
        let rest = rest::RestClient::new(config.clone());
        let grpc = grpc::GrpcClient::new(config.clone());
        let websocket = websocket::WebSocketClient::new(config.clone());
        let evm = Evm::new(config.clone());
        Self {
            config,
            rpc,
            rest,
            grpc,
            websocket,
            evm,
        }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn rpc(&self) -> &rpc::RpcClient {
        &self.rpc
    }

    pub fn rest(&self) -> &rest::RestClient {
        &self.rest
    }

    pub fn grpc(&self) -> &grpc::GrpcClient {
        &self.grpc
    }

    pub fn websocket(&self) -> &websocket::WebSocketClient {
        &self.websocket
    }

    pub fn auth(&self) -> Auth {
        Auth::new(self.rest.clone())
    }

    pub fn bank(&self) -> Bank {
        Bank::new(self.rest.clone())
    }

    pub fn staking(&self) -> Staking {
        Staking::new(self.rest.clone())
    }

    pub fn governance(&self) -> Governance {
        Governance::new(self.rest.clone())
    }

    pub fn transactions(&self) -> Transactions {
        Transactions::new(self.config.clone(), self.rest.clone(), self.rpc.clone())
    }

    pub fn evm(&self) -> &Evm {
        &self.evm
    }
}

