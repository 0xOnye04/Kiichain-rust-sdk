use kiichain_sdk::{Client, Config, ConfigBuilder, Network};
use std::env;

fn live_config() -> kiichain_sdk::Result<Config> {
    if env::var("KIICHAIN_RPC_URL").is_err()
        && env::var("KIICHAIN_REST_URL").is_err()
        && env::var("KIICHAIN_EVM_RPC_URL").is_err()
    {
        return Config::testnet();
    }

    let builder = ConfigBuilder::default()
        .network(Network::Custom)
        .chain_id(env::var("KIICHAIN_CHAIN_ID").unwrap_or_else(|_| "oro_1336-1".to_string()))
        .bech32_prefix(env::var("KIICHAIN_BECH32_PREFIX").unwrap_or_else(|_| "kii".to_string()))
        .rpc_url(env::var("KIICHAIN_RPC_URL").expect("KIICHAIN_RPC_URL is required"))?
        .rest_url(env::var("KIICHAIN_REST_URL").expect("KIICHAIN_REST_URL is required"))?
        .grpc_url(env::var("KIICHAIN_GRPC_URL").unwrap_or_else(|_| "http://127.0.0.1:9090".to_string()))?
        .websocket_url(
            env::var("KIICHAIN_WS_URL").unwrap_or_else(|_| "ws://127.0.0.1:26657/websocket".to_string()),
        )?
        .evm_rpc_url(env::var("KIICHAIN_EVM_RPC_URL").expect("KIICHAIN_EVM_RPC_URL is required"))?;

    builder.build()
}

#[tokio::test]
#[ignore = "runs against live KiiChain RPC infrastructure"]
async fn live_rpc_status_returns_height() {
    let client = Client::new(live_config().expect("valid live KiiChain config"));
    let height = client
        .rpc()
        .block_height()
        .await
        .expect("live KiiChain RPC status request should succeed");
    println!("live KiiChain RPC height: {height}");
    assert!(height > 0);
}

#[tokio::test]
#[ignore = "runs against live KiiChain EVM RPC infrastructure"]
async fn live_evm_chain_id_returns_hex() {
    let client = Client::new(live_config().expect("valid live KiiChain config"));
    let chain_id = client
        .evm()
        .chain_id()
        .await
        .expect("live KiiChain EVM chain_id request should succeed");
    println!("live KiiChain EVM chain id: {chain_id}");
    assert!(chain_id.starts_with("0x"));
}
