use kiichain_sdk::{account::Wallet, bank::Bank, types::{Coin, Fee}, Client, Config};

#[tokio::main]
async fn main() -> kiichain_sdk::Result<()> {
    let client = Client::new(Config::testnet()?);
    let (_mnemonic, wallet) = Wallet::generate(client.config().bech32_prefix.clone())?;
    let address = wallet.address()?;

    let msg = Bank::send_msg(&address, "kii1recipientaddress", vec![Coin::new("ukii", 1)]);
    let tx = client
        .transactions()
        .builder()
        .account_number(0)
        .sequence(0)
        .fee(Fee::new(vec![Coin::new("ukii", 5000)], 200_000))
        .memo("hello from rust")
        .message(msg)
        .sign(&wallet)?;

    println!("address: {address}");
    println!("signed tx: {}", serde_json::to_string_pretty(&tx)?);
    Ok(())
}

