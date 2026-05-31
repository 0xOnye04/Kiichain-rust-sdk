# KiiChain Rust SDK

Async Rust SDK for KiiChain's Cosmos and EVM environments.

## Highlights

- Async-first APIs powered by Tokio.
- Modular clients for RPC, REST, gRPC extension points, and WebSocket subscriptions.
- Wallet generation, mnemonic import, private key import/export, Bech32 address conversion, and secp256k1 signing.
- Typed modules for auth, bank, staking, governance, transactions, EVM JSON-RPC, ERC20 helpers, and precompile wrappers.


## Quickstart

```toml
[dependencies]
kiichain-sdk = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

```rust
use kiichain_sdk::{Client, Config};

#[tokio::main]
async fn main() -> kiichain_sdk::Result<()> {
    let client = Client::new(Config::testnet()?);
    let height = client.rpc().block_height().await?;
    println!("latest height: {height}");
    Ok(())
}
```

## Build A Transaction

```rust
use kiichain_sdk::{
    account::Wallet,
    bank::Bank,
    types::{Coin, Fee},
    Client, Config,
};

# async fn example() -> kiichain_sdk::Result<()> {
let client = Client::new(Config::testnet()?);
let (_mnemonic, wallet) = Wallet::generate("kii")?;
let from = wallet.address()?;
let msg = Bank::send_msg(&from, "kii1recipient", vec![Coin::new("akii", 1)]);

let signed = client
    .transactions()
    .builder()
    .account_number(1)
    .sequence(0)
    .fee(Fee::new(vec![Coin::new("akii", 5000)], 200_000))
    .message(msg)
    .sign(&wallet)?;
# Ok(())
# }
```

## Staking

```rust
use kiichain_sdk::{staking::Staking, types::Coin};

let msg = Staking::delegate_msg(
    "kii1delegator",
    "kiivaloper1validator",
    Coin::new("akii", 1_000_000),
);
```

## EVM

```rust
use kiichain_sdk::{Client, Config};

# async fn example() -> kiichain_sdk::Result<()> {
let client = Client::new(Config::testnet()?);
let chain_id = client.evm().chain_id().await?;
let erc20 = client.evm().erc20("0x0000000000000000000000000000000000000000");
let symbol = erc20.symbol().await?;
# Ok(())
# }
```

## Development

```bash
cargo fmt --all
cargo test --workspace
cargo doc --workspace --no-deps
```

## Testing Against Real KiiChain Endpoints

The normal test suite includes mocked RPC/REST servers so the crate can be tested offline and in CI. The SDK implementation itself uses real HTTP/WebSocket clients and configurable endpoints.

Run all offline tests:

```bash
cargo test --workspace
```

Run live smoke tests against the built-in testnet config:

```bash
cargo test --workspace --test live -- --ignored
```

Or point the live tests at your own KiiChain infrastructure:

```powershell
$env:KIICHAIN_CHAIN_ID="oro_1336-1"
$env:KIICHAIN_BECH32_PREFIX="kii"
$env:KIICHAIN_RPC_URL="https://rpc.uno.sentry.testnet.v3.kiivalidator.com"
$env:KIICHAIN_REST_URL="https://lcd.uno.sentry.testnet.v3.kiivalidator.com"
$env:KIICHAIN_EVM_RPC_URL="https://json-rpc.uno.sentry.testnet.v3.kiivalidator.com"
cargo test --workspace --test live -- --ignored
```

Coverage can be generated with `cargo llvm-cov` when installed:

```bash
cargo llvm-cov --workspace --html
```

## Notes

The SDK keeps transport code small and typed. REST and JSON-RPC calls are usable immediately; the gRPC module is an extension point intended for generated protobuf clients once KiiChain publishes canonical protobuf packages for Rust consumers.
