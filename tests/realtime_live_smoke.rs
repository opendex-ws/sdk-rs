//! Opt-in live smoke test against a real realtime endpoint.
//!
//! Run with:
//! ```sh
//! OPENDEX_WS_URL=wss://example.test/realtime cargo test --features websocket --test live_smoke -- --nocapture
//! ```
//! `OPENDEX_WS_TOKEN` is optional. The test is skipped when `OPENDEX_WS_URL` is
//! absent.

#![cfg(feature = "websocket")]

use opendex::realtime::{
    InboundMessage, RealtimeSession, SessionConfig, SessionOptions, WebSocketTransport,
};
use std::time::{Duration, Instant};

const EVENT_TIMEOUT: Duration = Duration::from_secs(10);
const PONG_TIMEOUT: Duration = Duration::from_secs(5);

fn drain(
    session: &mut RealtimeSession,
    inbound: &opendex::realtime::websocket::InboundReceiver,
) -> Result<usize, String> {
    let mut delivered = 0usize;
    while let Some(message) = inbound.try_next() {
        match message {
            InboundMessage::Text(text) => {
                session.receive_json(&text);
                delivered += 1;
            }
            InboundMessage::Closed { code, reason } => {
                return Err(format!("socket closed during smoke test: {code} {reason}"));
            }
        }
    }
    Ok(delivered)
}

#[test]
fn live_peg_prices_ping_and_close() {
    let Ok(url) = std::env::var("OPENDEX_WS_URL") else {
        eprintln!("live smoke skipped: OPENDEX_WS_URL is not set");
        return;
    };

    let transport = WebSocketTransport::connect(url).expect("websocket connect");
    let inbound = transport.inbound();
    let options = SessionOptions::new(Box::new(transport)).with_config(SessionConfig {
        reconnect_delay_ms: 0,
        ..Default::default()
    });
    let mut session = RealtimeSession::new(options).expect("session");

    if let Ok(token) = std::env::var("OPENDEX_WS_TOKEN") {
        session.auth(&token).expect("auth frame");
    }

    let handle = session.subscribe("peg-prices");
    let deadline = Instant::now() + EVENT_TIMEOUT;
    let mut received = false;
    while Instant::now() < deadline {
        session.advance_time(0);
        drain(&mut session, &inbound).expect("receive");
        if handle.next_event().is_some() {
            received = true;
            break;
        }
        if let Some(message) = inbound
            .recv_timeout(Duration::from_millis(100))
            .expect("inbound recv")
        {
            match message {
                InboundMessage::Text(text) => session.receive_json(&text),
                InboundMessage::Closed { code, reason } => {
                    panic!("socket closed before the first event: {code} {reason}")
                }
            }
        }
    }
    assert!(received, "no peg-prices event within 10s");

    session.ping().expect("ping frame");
    let pong_deadline = Instant::now() + PONG_TIMEOUT;
    while Instant::now() < pong_deadline && session.diagnostics().last_pong_at_ms.is_none() {
        session.advance_time(0);
        drain(&mut session, &inbound).expect("receive pong");
        if let Some(message) = inbound
            .recv_timeout(Duration::from_millis(100))
            .expect("inbound recv")
        {
            match message {
                InboundMessage::Text(text) => session.receive_json(&text),
                InboundMessage::Closed { code, reason } => {
                    panic!("socket closed before pong: {code} {reason}")
                }
            }
        }
    }
    assert!(
        session.diagnostics().last_pong_at_ms.is_some(),
        "no pong within 5s"
    );

    session.close();
}
