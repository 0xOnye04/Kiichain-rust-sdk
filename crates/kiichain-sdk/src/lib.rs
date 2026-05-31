//! Async Rust SDK for KiiChain.
//!
//! The crate is organized around typed service modules:
//! clients, accounts, auth, bank, staking, governance, transactions, EVM, and
//! KiiChain precompiles.
//!
//! ```no_run
//! use kiichain_sdk::{Client, Config};
//!
//! # async fn run() -> kiichain_sdk::Result<()> {
//! let client = Client::new(Config::testnet()?);
//! let height = client.rpc().block_height().await?;
//! println!("latest height: {height}");
//! # Ok(())
//! # }
//! ```

pub mod account;
pub mod auth;
pub mod bank;
pub mod client;
pub mod config;
pub mod error;
pub mod evm;
pub mod governance;
pub mod precompile;
pub mod staking;
pub mod transaction;
pub mod types;

pub use client::Client;
pub use config::{Config, ConfigBuilder, Network};
pub use error::{Error, Result};

