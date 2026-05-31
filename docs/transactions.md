# Transactions

Transactions are built with `Transactions::builder()`, populated with Cosmos messages, then signed with an account wallet.

The current SDK exposes JSON transaction envelopes and signing helpers. This keeps the SDK ergonomic for wallets and relayers while leaving room for generated protobuf transaction encoding as KiiChain publishes canonical Rust protobuf packages.

