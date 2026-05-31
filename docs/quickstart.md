# Quickstart

Create a client with a built-in network profile:

```rust
use kiichain_sdk::{Client, Config};

# async fn run() -> kiichain_sdk::Result<()> {
let client = Client::new(Config::testnet()?);
let height = client.rpc().block_height().await?;
# Ok(())
# }
```

For custom infrastructure, use `Config::builder()` and set the RPC, REST, gRPC, WebSocket, and EVM JSON-RPC endpoints.

