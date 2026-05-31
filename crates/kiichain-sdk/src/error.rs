use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("invalid configuration: {0}")]
    Config(String),
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("websocket error: {0}")]
    WebSocket(#[from] tokio_tungstenite::tungstenite::Error),
    #[error("url parse error: {0}")]
    Url(#[from] url::ParseError),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("bech32 error: {0}")]
    Bech32(#[from] bech32::Error),
    #[error("bip39 error: {0}")]
    Bip39(#[from] bip39::Error),
    #[error("crypto error: {0}")]
    Crypto(String),
    #[error("rpc error {code}: {message}")]
    Rpc { code: i64, message: String },
    #[error("missing field: {0}")]
    MissingField(&'static str),
    #[error("unsupported operation: {0}")]
    Unsupported(&'static str),
}

