//! WebSocket broadcaster plugin — streams translations to connected clients

use crate::plugin::{Plugin, PluginCapability, PluginManifest};
use bbb_translate::Translation;
use tokio::sync::broadcast;
use tracing::{debug, error, info, warn};

/// Plugin that broadcasts translations over WebSocket to connected clients
pub struct WebSocketBroadcaster {
    manifest: PluginManifest,
    port: u16,
    tx: broadcast::Sender<String>,
    _rx: broadcast::Receiver<String>,
}

impl WebSocketBroadcaster {
    /// Create a new WebSocket broadcaster on the given port
    pub fn new(port: u16) -> Self {
        let (tx, rx) = broadcast::channel(100);
        Self {
            manifest: PluginManifest {
                name: "websocket-broadcaster".to_string(),
                version: "1.0.0".to_string(),
                capabilities: vec![PluginCapability::Export],
                is_wasm: false,
            },
            port,
            tx,
            _rx: rx,
        }
    }

    /// Get a clone of the broadcast sender (for starting the server)
    pub fn sender(&self) -> broadcast::Sender<String> {
        self.tx.clone()
    }

    /// Get the configured port
    pub fn port(&self) -> u16 {
        self.port
    }

    /// Spawn the WebSocket server as a background task
    pub fn start(&self) -> tokio::task::JoinHandle<()> {
        let port = self.port;
        let tx = self.tx.clone();
        tokio::spawn(async move {
            if let Err(e) = Self::start_server(port, tx).await {
                error!("WebSocket server error: {}", e);
            }
        })
    }

    /// Start the WebSocket server (call from async context)
    pub async fn start_server(
        port: u16,
        tx: broadcast::Sender<String>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        use tokio::net::TcpListener;
        use tokio_tungstenite::accept_async;

        let addr = format!("0.0.0.0:{}", port);
        let listener = TcpListener::bind(&addr).await?;
        info!("WebSocket server listening on ws://{}", addr);

        loop {
            match listener.accept().await {
                Ok((stream, peer)) => {
                    info!("WebSocket client connected: {}", peer);
                    let mut rx = tx.subscribe();

                    tokio::spawn(async move {
                        match accept_async(stream).await {
                            Ok(ws_stream) => {
                                use futures::SinkExt;
                                use futures::StreamExt;
                                let (mut write, _read) = ws_stream.split();

                                while let Ok(msg) = rx.recv().await {
                                    use tokio_tungstenite::tungstenite::Message;
                                    if write.send(Message::Text(msg)).await.is_err() {
                                        debug!("WebSocket client disconnected: {}", peer);
                                        break;
                                    }
                                }
                            }
                            Err(e) => {
                                warn!("WebSocket handshake failed for {}: {}", peer, e);
                            }
                        }
                    });
                }
                Err(e) => {
                    error!("WebSocket accept error: {}", e);
                }
            }
        }
    }
}

impl Plugin for WebSocketBroadcaster {
    fn manifest(&self) -> &PluginManifest {
        &self.manifest
    }

    fn on_pipeline_start(&self) {
        info!("WebSocket broadcaster starting on port {}", self.port);
        let port = self.port;
        let tx = self.tx.clone();
        tokio::spawn(async move {
            if let Err(e) = Self::start_server(port, tx).await {
                error!("WebSocket server error: {}", e);
            }
        });
    }

    fn on_translation(&self, translation: &Translation) -> Option<String> {
        let json = serde_json::json!({
            "type": "translation",
            "text": translation.text,
            "source_language": translation.source_language.as_code(),
            "target_language": translation.target_language.as_code(),
            "confidence": translation.confidence,
        });

        let msg = json.to_string();
        match self.tx.send(msg) {
            Ok(n) => {
                debug!("Broadcast translation to {} clients", n);
            }
            Err(_) => {
                // No receivers — that's fine, no clients connected
            }
        }

        None // Don't modify the translation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_websocket_broadcaster_creation() {
        let ws = WebSocketBroadcaster::new(9090);
        assert_eq!(ws.port(), 9090);
        assert_eq!(ws.manifest().name, "websocket-broadcaster");
    }

    #[test]
    fn test_broadcast_translation() {
        let ws = WebSocketBroadcaster::new(9091);
        let mut rx = ws.sender().subscribe();

        let t = Translation {
            text: "Hello world".to_string(),
            source_language: bbb_types::Language::En,
            target_language: bbb_types::Language::Es,
            confidence: 0.9,
            alternatives: vec![],
        };
        ws.on_translation(&t);

        // Should have received the broadcast
        let msg = rx.try_recv().unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&msg).unwrap();
        assert_eq!(parsed["type"], "translation");
        assert_eq!(parsed["text"], "Hello world");
        assert_eq!(parsed["source_language"], "en");
    }

    #[test]
    fn test_broadcast_no_receivers() {
        let ws = WebSocketBroadcaster::new(9092);
        // Don't subscribe — no receivers

        let t = Translation {
            text: "test".to_string(),
            source_language: bbb_types::Language::En,
            target_language: bbb_types::Language::Es,
            confidence: 0.9,
            alternatives: vec![],
        };
        // Should not panic
        ws.on_translation(&t);
    }
}
