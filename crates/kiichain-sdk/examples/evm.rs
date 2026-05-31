use kiichain_sdk::{Client, Config};

#[tokio::main]
async fn main() -> kiichain_sdk::Result<()> {
    let client = Client::new(Config::testnet()?);
    let chain_id = client.evm().chain_id().await?;
    println!("EVM chain id: {chain_id}");
    Ok(())
}

