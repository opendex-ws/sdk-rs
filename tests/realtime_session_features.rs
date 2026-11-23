//! Integration tests for `update_source` / `source_updated` and auth-owned
//! system subscription delivery.

use opendex::realtime::{
    FakeTransport, ManualClock, RealtimeSession, SessionOptions, SubscriptionStatus, TopicAuth,
    TopicMetadata,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn topics() -> BTreeMap<String, TopicMetadata> {
    BTreeMap::from([
        (
            "page:scanner".to_string(),
            TopicMetadata {
                auth: TopicAuth::None,
                auth_owned: false,
            },
        ),
        (
            "user:u1".to_string(),
            TopicMetadata {
                auth: TopicAuth::Required,
                auth_owned: true,
            },
        ),
        (
            "peg-prices".to_string(),
            TopicMetadata {
                auth: TopicAuth::None,
                auth_owned: false,
            },
        ),
    ])
}

fn session() -> (RealtimeSession, FakeTransport) {
    let transport = FakeTransport::new();
    let handle = transport.clone();
    let options = SessionOptions::with_manual_clock(Box::new(transport), ManualClock::new())
        .with_topics(topics());
    (RealtimeSession::new(options).expect("session"), handle)
}

fn acknowledge_subscribe(
    session: &mut RealtimeSession,
    transport: &FakeTransport,
    topic: &str,
    sub_id: &str,
) {
    let request_id = transport.last_request_id().expect("subscribe request id");
    session.receive(json!({
        "type": "subscribed",
        "topic": topic,
        "subId": sub_id,
        "requestId": request_id,
    }));
}

#[test]
fn update_source_sends_frame_and_applies_source_state() {
    let (mut session, transport) = session();
    let handle = session.subscribe("page:scanner");
    acknowledge_subscribe(&mut session, &transport, "page:scanner", "s1");
    assert_eq!(handle.status(), SubscriptionStatus::Ready);

    session
        .update_source(&handle.id(), "activeTrades", json!({"cursor": "c1"}))
        .expect("update_source");

    let frames = transport.sent_frames();
    let frame = frames.last().expect("update_source frame");
    assert_eq!(frame["type"], json!("update_source"));
    assert_eq!(frame["subId"], json!("s1"));
    assert_eq!(frame["source"], json!("activeTrades"));
    assert_eq!(frame["params"], json!({"cursor": "c1"}));
    let request_id = frame["requestId"]
        .as_str()
        .expect("correlated requestId")
        .to_string();

    session.receive(json!({
        "type": "source_updated",
        "requestId": request_id,
        "source": "activeTrades",
        "state": {"cursor": "c1", "items": []},
    }));

    assert_eq!(
        session
            .source_state(&handle.id(), "activeTrades")
            .expect("stored source state"),
        json!({"cursor": "c1", "items": []})
    );
    let events = session.take_protocol_events();
    assert!(events.iter().any(|event| {
        event["type"] == json!("source-updated")
            && event["topic"] == json!("page:scanner")
            && event["source"] == json!("activeTrades")
    }));

    // A stale or unknown acknowledgement is protocol-only.
    session.receive(json!({
        "type": "source_updated",
        "requestId": "missing",
        "source": "activeTrades",
        "state": {"cursor": "stale"},
    }));
    assert_eq!(
        session
            .source_state(&handle.id(), "activeTrades")
            .expect("stored source state"),
        json!({"cursor": "c1", "items": []})
    );
    assert!(session
        .take_protocol_events()
        .iter()
        .any(|event| event["type"] == json!("unmatched-request-id")));
}

#[test]
fn update_source_times_out_without_correlated_ack() {
    let (mut session, transport) = session();
    let handle = session.subscribe("page:scanner");
    acknowledge_subscribe(&mut session, &transport, "page:scanner", "s1");

    session
        .update_source(&handle.id(), "candles", json!({"timeframe": "1m"}))
        .expect("update_source");
    assert_eq!(session.diagnostics().pending_commands, 1);

    session.advance_time(10_001);
    assert_eq!(session.diagnostics().pending_commands, 0);
    assert!(session.take_protocol_events().iter().any(|event| {
        event["type"] == json!("subscription-error")
            && event["error"]["code"] == json!("COMMAND_TIMEOUT")
    }));
}

#[test]
fn auth_owned_subscription_receives_routed_events() {
    let (mut session, transport) = session();
    session.auth("token-1").expect("auth");
    let auth_frame = transport.sent_frames().last().cloned().expect("auth frame");
    assert_eq!(auth_frame["type"], json!("auth"));

    session.receive(json!({"type": "auth_success", "userId": "u1"}));
    let protocol = session.take_protocol_events();
    assert!(
        !protocol
            .iter()
            .any(|event| event["type"] == json!("auth-changed")),
        "initial authentication must not emit auth-changed"
    );

    session.receive(json!({
        "type": "subscribed",
        "topic": "user:u1",
        "subId": "s-user",
        "windows": {"user:u1": {"windowId": "w-user", "endCursor": "c1"}},
    }));
    assert_eq!(session.system_subscriptions().len(), 1);
    let system = session.system_subscriptions()[0].clone();
    assert!(system.routing_topics.contains("user:u1"));
    assert_eq!(
        system
            .windows
            .get("user:u1")
            .map(|window| window.window_id.as_str()),
        Some("w-user")
    );

    session.receive(json!({
        "topic": "user:u1",
        "event": "USER_SETTINGS",
        "data": {"theme": "dark"},
    }));
    let event = system.next_event().expect("system event");
    assert_eq!(event.event.as_deref(), Some("USER_SETTINGS"));
    assert_eq!(event.data["theme"], json!("dark"));

    // Wrong window and unrelated topics are not delivered.
    session.receive(json!({
        "topic": "user:u1",
        "event": "USER_SETTINGS",
        "data": {"theme": "wrong"},
        "meta": {"windowId": "w-other"},
    }));
    session.receive(json!({
        "topic": "user:u2",
        "event": "USER_SETTINGS",
        "data": {"theme": "other"},
    }));
    assert!(system.next_event().is_none());

    session.deauth().expect("deauth");
    let request_id = transport.last_request_id().expect("unauth request id");
    session.receive(json!({"type": "unauth_success", "requestId": request_id}));
    assert_eq!(session.system_subscriptions().len(), 0);
}

#[test]
fn system_events_are_independent_of_logical_handles() {
    let (mut session, transport) = session();
    session.auth("token-1").expect("auth");
    session.receive(json!({"type": "auth_success", "userId": "u1"}));
    session.receive(json!({
        "type": "subscribed",
        "topic": "user:u1",
        "subId": "s-user",
    }));

    let handle = session.subscribe("peg-prices");
    acknowledge_subscribe(&mut session, &transport, "peg-prices", "s-peg");
    assert_eq!(handle.status(), SubscriptionStatus::Ready);

    session.receive(json!({
        "topic": "user:u1",
        "event": "USER_CALLS",
        "data": {"calls": []},
    }));
    assert_eq!(session.system_subscriptions()[0].event_count(), 1);
    assert!(handle.next_event().is_none());

    session.receive(json!({
        "topic": "peg-prices",
        "event": "PEG_PRICES",
        "data": {"prices": {"SOL": "1"}},
    }));
    assert_eq!(session.system_subscriptions()[0].event_count(), 1);
    let event: Value = handle.next_event().unwrap().to_value();
    assert_eq!(event["event"], json!("PEG_PRICES"));
}
