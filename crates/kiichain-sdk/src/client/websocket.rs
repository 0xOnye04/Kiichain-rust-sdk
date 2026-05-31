use crate::{Config, Result};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio_tungstenite::connect_async;

#[derive(Clone)]
pub struct WebSocketClient {
    config: Config,
}

impl WebSocketClient {
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    pub async fn subscribe(&self, query: &str) -> Result<Subscription> {
        let (mut socket, _) = connect_async(self.config.websocket_url.as_str()).await?;
        socket
            .send(
                json!({
                    "jsonrpc": "2.0",
                    "method": "subscribe",
                    "id": "kiichain-sdk",
                    "params": { "query": query }
                })
                .to_string()
                .into(),
            )
            .await?;
        Ok(Subscription { socket })
    }
}

pub struct Subscription {
    socket: tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
}

impl Subscription {
    pub async fn next_json(&mut self) -> Result<Option<Value>> {
        while let Some(message) = self.socket.next().await {
            let message = message?;
            if message.is_text() {
                return Ok(Some(serde_json::from_str(message.to_text()?)?));
            }
        }
        Ok(None)
    }
}

