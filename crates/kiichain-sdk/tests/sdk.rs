use httpmock::prelude::*;
use kiichain_sdk::{
    account::{convert_address_prefix, Wallet},
    bank::Bank,
    evm::decode_abi_string,
    types::Coin,
    Client, Config, Network,
};

fn mock_config(server: &MockServer) -> Config {
    Config::builder()
        .network(Network::Local)
        .chain_id("kiichain-test")
        .bech32_prefix("kii")
        .rpc_url(server.url("/")) .unwrap()
        .rest_url(server.url("/")) .unwrap()
        .grpc_url("http://127.0.0.1:9090").unwrap()
        .websocket_url("ws://127.0.0.1:26657/websocket").unwrap()
        .evm_rpc_url(server.url("/")) .unwrap()
        .build()
        .unwrap()
}

#[test]
fn wallet_generates_and_converts_address() {
    let (_mnemonic, wallet) = Wallet::generate("kii").unwrap();
    let address = wallet.address().unwrap();
    assert!(address.starts_with("kii1"));
    let converted = convert_address_prefix(&address, "cosmos").unwrap();
    assert!(converted.starts_with("cosmos1"));
}

#[test]
fn bank_send_msg_is_typed() {
    let msg = Bank::send_msg("kii1from", "kii1to", vec![Coin::new("ukii", 42)]);
    assert_eq!(msg["@type"], "/cosmos.bank.v1beta1.MsgSend");
    assert_eq!(msg["amount"][0]["amount"], "42");
}

#[test]
fn evm_decodes_abi_string() {
    let raw = "0x0000000000000000000000000000000000000000000000000000000000000020\
               0000000000000000000000000000000000000000000000000000000000000003\
               4b49490000000000000000000000000000000000000000000000000000000000";
    assert_eq!(decode_abi_string(raw), Some("KII".to_string()));
}

#[tokio::test]
async fn rpc_status_uses_mock_server() {
    let server = MockServer::start();
    server.mock(|when, then| {
        when.method(POST).path("/");
        then.status(200).json_body_obj(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "result": {
                "sync_info": {
                    "latest_block_height": "123"
                }
            }
        }));
    });
    let client = Client::new(mock_config(&server));
    assert_eq!(client.rpc().block_height().await.unwrap(), 123);
}

#[tokio::test]
async fn rest_balance_uses_mock_server() {
    let server = MockServer::start();
    server.mock(|when, then| {
        when.method(GET)
            .path("/cosmos/bank/v1beta1/balances/kii1addr");
        then.status(200).json_body_obj(&serde_json::json!({
            "balances": [{ "denom": "ukii", "amount": "7" }],
            "pagination": null
        }));
    });
    let client = Client::new(mock_config(&server));
    let balances = client.bank().balances("kii1addr").await.unwrap();
    assert_eq!(balances, vec![Coin::new("ukii", 7)]);
}

