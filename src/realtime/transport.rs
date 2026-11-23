//! Transport boundary for the synchronous core.
//!
//! Production adapters implement [`Transport`] over a WebSocket and feed inbound
//! frames into [`crate::realtime::session::RealtimeSession::receive`]. Tests use
//! [`FakeTransport`], which records outbound JSON frames and can be inspected
//! through a cheaply cloneable handle.

use serde_json::Value;
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub struct TransportError {
    pub message: String,
}

impl TransportError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for TransportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.message)
    }
}

impl std::error::Error for TransportError {}

pub trait Transport {
    /// Send one serialized JSON text frame.
    fn send(&mut self, frame: &str) -> Result<(), TransportError>;

    /// Close the transport. The session does not call this after an unexpected close.
    fn close(&mut self, code: u16, reason: &str);
}

#[derive(Debug, Default)]
pub struct FakeTransportState {
    pub sent: Vec<String>,
    pub sent_frames: Vec<Value>,
    pub closed: bool,
    pub close_code: Option<u16>,
    pub close_reason: Option<String>,
}

/// In-memory transport used by the conformance runner and unit tests.
#[derive(Debug, Clone, Default)]
pub struct FakeTransport {
    state: Rc<RefCell<FakeTransportState>>,
}

impl FakeTransport {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn sent_frames(&self) -> Vec<Value> {
        self.state.borrow().sent_frames.clone()
    }

    pub fn sent_count(&self) -> usize {
        self.state.borrow().sent.len()
    }

    pub fn sent_text(&self) -> Vec<String> {
        self.state.borrow().sent.clone()
    }

    pub fn clear(&self) {
        let mut state = self.state.borrow_mut();
        state.sent.clear();
        state.sent_frames.clear();
    }

    pub fn is_closed(&self) -> bool {
        self.state.borrow().closed
    }

    pub fn close_code(&self) -> Option<u16> {
        self.state.borrow().close_code
    }

    pub fn close_reason(&self) -> Option<String> {
        self.state.borrow().close_reason.clone()
    }

    pub fn last_request_id(&self) -> Option<String> {
        self.state
            .borrow()
            .sent_frames
            .iter()
            .rev()
            .find_map(|frame| {
                frame
                    .get("requestId")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
    }
}

impl Transport for FakeTransport {
    fn send(&mut self, frame: &str) -> Result<(), TransportError> {
        let mut state = self.state.borrow_mut();
        if state.closed {
            return Err(TransportError::new("transport is closed"));
        }
        let parsed: Value = serde_json::from_str(frame)
            .map_err(|error| TransportError::new(format!("invalid outbound JSON: {error}")))?;
        state.sent.push(frame.to_string());
        state.sent_frames.push(parsed);
        Ok(())
    }

    fn close(&mut self, code: u16, reason: &str) {
        let mut state = self.state.borrow_mut();
        state.closed = true;
        state.close_code = Some(code);
        state.close_reason = Some(reason.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fake_transport_records_frames() {
        let mut transport = FakeTransport::new();
        transport
            .send(r#"{"type":"ping","requestId":"ping-1"}"#)
            .unwrap();
        assert_eq!(transport.sent_count(), 1);
        assert_eq!(transport.last_request_id().as_deref(), Some("ping-1"));
        transport.close(1000, "bye");
        assert!(transport.is_closed());
        assert!(transport.send("{}").is_err());
    }
}
