//! Optional blocking WebSocket transport built on `tungstenite`.
//!
//! The synchronous core owns a [`Transport`]. This adapter runs the socket on a
//! dedicated background thread, forwards outbound text frames through a channel,
//! and exposes inbound frames as [`InboundMessage`] values for the caller to feed
//! into [`crate::realtime::RealtimeSession::receive`].
//!
//! The adapter intentionally has no reconnect, TLS, or session logic: those stay
//! in the core or in the caller.

use crate::realtime::transport::{Transport, TransportError};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{connect, Message};

fn install_tls_provider() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

const READ_POLL_INTERVAL: Duration = Duration::from_millis(25);

/// One inbound frame or close notification from the socket thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InboundMessage {
    Text(String),
    Closed { code: u16, reason: String },
}

enum Command {
    Text(String),
    Close { code: u16, reason: String },
    Shutdown,
}

/// Cloneable, non-blocking view of the inbound queue.
#[derive(Clone)]
pub struct InboundReceiver {
    receiver: Arc<Mutex<Receiver<InboundMessage>>>,
}

impl InboundReceiver {
    /// Return the next inbound message without blocking.
    pub fn try_next(&self) -> Option<InboundMessage> {
        let receiver = self.receiver.lock().ok()?;
        receiver.try_recv().ok()
    }

    /// Wait up to `timeout` for the next message. `Ok(None)` means the timeout
    /// elapsed (or the socket thread exited).
    pub fn recv_timeout(
        &self,
        timeout: Duration,
    ) -> Result<Option<InboundMessage>, TransportError> {
        let receiver = self
            .receiver
            .lock()
            .map_err(|_| TransportError::new("inbound queue lock poisoned"))?;
        match receiver.recv_timeout(timeout) {
            Ok(message) => Ok(Some(message)),
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => Ok(None),
        }
    }
}

/// Blocking `tungstenite` transport for `ws://` and `wss://` endpoints.
///
/// TLS uses rustls with bundled WebPKI roots; the `websocket` feature enables it.
pub struct WebSocketTransport {
    outbound: Sender<Command>,
    inbound: InboundReceiver,
    closed: bool,
    worker: Option<JoinHandle<()>>,
}

impl WebSocketTransport {
    /// Open a blocking WebSocket connection and start the reader thread.
    pub fn connect(url: impl Into<String>) -> Result<Self, TransportError> {
        let url = url.into();
        install_tls_provider();
        let (outbound, commands) = mpsc::channel();
        let (inbound_tx, inbound_rx) = mpsc::channel();
        let (ready_tx, ready_rx) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("opendex-realtime-ws".into())
            .spawn(move || run_socket(&url, commands, inbound_tx, ready_tx))
            .map_err(|error| {
                TransportError::new(format!("cannot start websocket thread: {error}"))
            })?;
        match ready_rx.recv() {
            Ok(Ok(())) => Ok(Self {
                outbound,
                inbound: InboundReceiver {
                    receiver: Arc::new(Mutex::new(inbound_rx)),
                },
                closed: false,
                worker: Some(worker),
            }),
            Ok(Err(error)) => {
                let _ = worker.join();
                Err(error)
            }
            Err(_) => {
                let _ = worker.join();
                Err(TransportError::new(
                    "websocket thread exited during handshake",
                ))
            }
        }
    }

    /// Cloneable handle for reading inbound frames.
    pub fn inbound(&self) -> InboundReceiver {
        self.inbound.clone()
    }
}

impl Transport for WebSocketTransport {
    fn send(&mut self, frame: &str) -> Result<(), TransportError> {
        if self.closed {
            return Err(TransportError::new("transport is closed"));
        }
        self.outbound
            .send(Command::Text(frame.to_string()))
            .map_err(|_| TransportError::new("websocket thread is not running"))
    }

    fn close(&mut self, code: u16, reason: &str) {
        if self.closed {
            return;
        }
        self.closed = true;
        let _ = self.outbound.send(Command::Close {
            code,
            reason: reason.to_string(),
        });
    }
}

impl Drop for WebSocketTransport {
    fn drop(&mut self) {
        let _ = self.outbound.send(Command::Shutdown);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn run_socket(
    url: &str,
    commands: Receiver<Command>,
    inbound: Sender<InboundMessage>,
    ready: Sender<Result<(), TransportError>>,
) {
    let (mut socket, _response) = match connect(url) {
        Ok(connection) => connection,
        Err(error) => {
            let _ = ready.send(Err(TransportError::new(format!(
                "websocket handshake failed: {error}"
            ))));
            return;
        }
    };
    if let MaybeTlsStream::Plain(stream) = socket.get_mut() {
        let _ = stream.set_read_timeout(Some(READ_POLL_INTERVAL));
    }
    if ready.send(Ok(())).is_err() {
        return;
    }

    loop {
        loop {
            match commands.try_recv() {
                Ok(Command::Text(text)) => {
                    if let Err(error) = socket.send(Message::text(text)) {
                        let _ = inbound.send(InboundMessage::Closed {
                            code: 1006,
                            reason: format!("websocket send failed: {error}"),
                        });
                        return;
                    }
                }
                Ok(Command::Close { code, reason }) => {
                    let frame = tungstenite::protocol::CloseFrame {
                        code: code.into(),
                        reason: reason.clone().into(),
                    };
                    let _ = socket.send(Message::Close(Some(frame)));
                    let _ = socket.flush();
                    let _ = inbound.send(InboundMessage::Closed { code, reason });
                    return;
                }
                Ok(Command::Shutdown) => {
                    let _ = socket.close(None);
                    let _ = socket.flush();
                    return;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }

        match socket.read() {
            Ok(Message::Text(text)) => {
                if inbound
                    .send(InboundMessage::Text(text.as_str().to_string()))
                    .is_err()
                {
                    return;
                }
            }
            Ok(Message::Binary(bytes)) => {
                if let Ok(text) = String::from_utf8(bytes.to_vec()) {
                    if inbound.send(InboundMessage::Text(text)).is_err() {
                        return;
                    }
                }
            }
            Ok(Message::Close(frame)) => {
                let (code, reason) = close_details(frame);
                let _ = inbound.send(InboundMessage::Closed { code, reason });
                return;
            }
            Ok(Message::Ping(_) | Message::Pong(_) | Message::Frame(_)) => {
                let _ = socket.flush();
            }
            Err(tungstenite::Error::Io(error))
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                // Read poll interval elapsed; loop to drain outbound commands.
            }
            Err(tungstenite::Error::ConnectionClosed) => {
                let _ = inbound.send(InboundMessage::Closed {
                    code: 1000,
                    reason: String::new(),
                });
                return;
            }
            Err(error) => {
                let _ = inbound.send(InboundMessage::Closed {
                    code: 1006,
                    reason: format!("websocket read failed: {error}"),
                });
                return;
            }
        }
    }
}

fn close_details(frame: Option<tungstenite::protocol::CloseFrame>) -> (u16, String) {
    match frame {
        Some(frame) => (u16::from(frame.code), frame.reason.to_string()),
        None => (1005, String::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn forwards_frames_and_close_handshake() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("listener");
        let address = listener.local_addr().expect("local address");
        let server = thread::spawn(move || {
            let (stream, _peer) = listener.accept().expect("accept");
            let mut socket = tungstenite::accept(stream).expect("server handshake");
            let request = socket.read().expect("client frame");
            assert_eq!(request.to_text().expect("text frame"), r#"{"type":"ping"}"#);
            socket
                .send(Message::text(r#"{"type":"pong"}"#))
                .expect("server send");
            match socket.read().expect("close frame") {
                Message::Close(Some(frame)) => {
                    assert_eq!(u16::from(frame.code), 1000);
                    assert_eq!(frame.reason.as_str(), "bye");
                }
                other => panic!("expected close frame, got {other:?}"),
            }
        });

        let mut transport =
            WebSocketTransport::connect(format!("ws://{address}")).expect("connect");
        transport.send(r#"{"type":"ping"}"#).expect("client send");
        let inbound = transport.inbound();
        let message = inbound
            .recv_timeout(Duration::from_secs(2))
            .expect("recv")
            .expect("inbound message");
        assert_eq!(
            message,
            InboundMessage::Text(r#"{"type":"pong"}"#.to_string())
        );

        transport.close(1000, "bye");
        let closed = loop {
            match inbound
                .recv_timeout(Duration::from_secs(2))
                .expect("close recv")
            {
                Some(message) => break message,
                None => continue,
            }
        };
        assert_eq!(
            closed,
            InboundMessage::Closed {
                code: 1000,
                reason: "bye".to_string(),
            }
        );
        server.join().expect("server thread");
    }
}
