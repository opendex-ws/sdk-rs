//! Production-hardening tests: token providers and frame limits.

use opendex::realtime::{
    AuthReason, FakeTransport, ManualClock, RealtimeError, RealtimeSession, SessionConfig,
    SessionOptions, TokenProvider, TopicAuth, TopicMetadata,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

fn topics() -> BTreeMap<String, TopicMetadata> {
    BTreeMap::from([(
        "peg-prices".to_string(),
        TopicMetadata {
            auth: TopicAuth::None,
            auth_owned: false,
        },
    )])
}

fn session_with_config(config: SessionConfig) -> (RealtimeSession, FakeTransport) {
    let transport = FakeTransport::new();
    let handle = transport.clone();
    let options = SessionOptions::with_manual_clock(Box::new(transport), ManualClock::new())
        .with_topics(topics())
        .with_config(config);
    (RealtimeSession::new(options).expect("session"), handle)
}

struct RecordingProvider {
    tokens: Vec<&'static str>,
    reasons: Mutex<Vec<AuthReason>>,
    calls: Mutex<usize>,
}

impl RecordingProvider {
    fn new(tokens: Vec<&'static str>) -> Self {
        Self {
            tokens,
            reasons: Mutex::new(Vec::new()),
            calls: Mutex::new(0),
        }
    }

    fn reasons(&self) -> Vec<AuthReason> {
        self.reasons.lock().expect("reasons").clone()
    }
}

impl TokenProvider for RecordingProvider {
    fn token(&self, reason: AuthReason) -> Result<Option<String>, RealtimeError> {
        self.reasons.lock().expect("reasons").push(reason);
        let mut calls = self.calls.lock().expect("calls");
        let token = self.tokens.get(*calls).copied().map(str::to_string);
        *calls += 1;
        Ok(token)
    }
}

#[test]
fn token_provider_supplies_connect_and_reconnect_auth() {
    let transport = FakeTransport::new();
    let provider = Arc::new(RecordingProvider::new(vec!["token-1", "token-2"]));
    let config = SessionConfig {
        reconnect_delay_ms: 0,
        ..Default::default()
    };
    let options =
        SessionOptions::with_manual_clock(Box::new(transport.clone()), ManualClock::new())
            .with_topics(topics())
            .with_config(config)
            .with_token_provider(provider.clone());
    let mut session = RealtimeSession::new(options).expect("session");

    session.connect().expect("connect");
    let sent = transport.sent_frames();
    assert_eq!(sent[0]["type"], json!("auth"));
    assert_eq!(sent[0]["token"], json!("token-1"));
    session.receive(json!({"type": "auth_success", "userId": "u1"}));
    assert_eq!(session.diagnostics().auth_state, "authenticated");

    let handle = session.subscribe("peg-prices");
    let request_id = handle.request_id().expect("subscribe request id");
    session.receive(json!({
        "type": "subscribed",
        "topic": "peg-prices",
        "subId": "s1",
        "requestId": request_id,
    }));

    session.transport_close(1006, "network");
    session.advance_time(0);

    let auth_tokens: Vec<Value> = transport
        .sent_frames()
        .into_iter()
        .filter(|frame| frame["type"] == json!("auth"))
        .map(|frame| frame["token"].clone())
        .collect();
    assert_eq!(auth_tokens, vec![json!("token-1"), json!("token-2")]);
    assert_eq!(
        provider.reasons(),
        vec![AuthReason::Connect, AuthReason::Reconnect]
    );
}

#[test]
fn oversized_frames_emit_protocol_events() {
    let config = SessionConfig {
        max_frame_bytes: 100,
        ..Default::default()
    };
    let (mut session, _transport) = session_with_config(config);

    session.receive_json(&"x".repeat(101));
    let events = session.take_protocol_events();
    let event = events.last().expect("oversized event");
    assert_eq!(event["type"], json!("frame-too-large"));
    assert_eq!(event["bytes"], json!(101));
    assert_eq!(event["limit"], json!(100));

    session.receive(json!({"payload": "x".repeat(101)}));
    assert_eq!(
        session.protocol_events().last().expect("value event")["type"],
        json!("frame-too-large")
    );
}

#[test]
fn deeply_nested_frames_emit_protocol_events() {
    let config = SessionConfig {
        max_json_depth: 4,
        ..Default::default()
    };
    let (mut session, _transport) = session_with_config(config);

    session.receive(json!({"a": {"b": {"c": {"d": {"e": 1}}}}}));
    let events = session.take_protocol_events();
    let event = events.last().expect("deep event");
    assert_eq!(event["type"], json!("frame-too-deep"));
    assert_eq!(event["limit"], json!(4));

    session.receive_json(r#"{"a":{"b":{"c":{"d":{"e":1}}}}}"#);
    assert_eq!(
        session.protocol_events().last().expect("deep json")["type"],
        json!("frame-too-deep")
    );

    // Deep enough to trip serde_json's own recursion limit: still a protocol
    // event rather than a malformed-frame parse failure.
    let deeply_nested = format!("{}{}", "[".repeat(200), "]".repeat(200));
    session.receive_json(&deeply_nested);
    assert_eq!(
        session.protocol_events().last().expect("very deep json")["type"],
        json!("frame-too-deep")
    );

    // The session remains usable after rejecting both frames.
    let handle = session.subscribe("peg-prices");
    let request_id = handle.request_id().expect("subscribe request id");
    session.receive(json!({
        "type": "subscribed",
        "topic": "peg-prices",
        "subId": "s1",
        "requestId": request_id,
    }));
    session.receive(json!({
        "type": "PEG_PRICES",
        "topic": "peg-prices",
        "event": "PEG_PRICES",
        "data": {"prices": {"SOL": "1"}},
    }));
    assert!(handle.next_event().is_some());
}
