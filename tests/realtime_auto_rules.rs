//! Baseline rules generated from the OpenAPI x-websocket-v2 metadata.

use opendex::realtime::{
    FakeTransport, ManualClock, RealtimeSession, SessionOptions, SubscriptionStatus,
};
use serde_json::{json, Value};

fn session(topics: &[&str]) -> (RealtimeSession, FakeTransport) {
    let transport = FakeTransport::new();
    let mut map = std::collections::BTreeMap::new();
    for topic in topics {
        map.insert(
            (*topic).to_string(),
            opendex::realtime::TopicMetadata {
                auth: opendex::realtime::TopicAuth::None,
                auth_owned: false,
            },
        );
    }
    let options =
        SessionOptions::with_manual_clock(Box::new(transport.clone()), ManualClock::new())
            .with_standard_rules()
            .with_topics(map);
    (RealtimeSession::new(options).expect("session"), transport)
}

fn acknowledge(session: &mut RealtimeSession, transport: &FakeTransport, topic: &str) {
    let frame = transport.sent_frames().pop().expect("subscribe frame");
    session.receive(json!({
        "type": "subscribed",
        "topic": topic,
        "subId": "s-1",
        "requestId": frame.get("requestId").cloned().unwrap_or(Value::Null),
    }));
}

#[test]
fn auto_single_rule_keeps_latest_snapshot() {
    let (mut session, transport) = session(&["scanner:stats"]);
    let handle = session.subscribe("scanner:stats");
    acknowledge(&mut session, &transport, "scanner:stats");
    session.receive(json!({
        "type": "SCANNER_OVERVIEW",
        "topic": "scanner:stats",
        "event": "SCANNER_OVERVIEW",
        "data": {"total": {"volumeUsd": 10}},
    }));
    session.flush_all();

    let batch = handle.next_batch().expect("batch");
    assert_eq!(batch.state, json!({"total": {"volumeUsd": 10}}));
}

#[test]
fn auto_page_rule_upserts_updates() {
    let (mut session, transport) = session(&["trades:active"]);
    session.auth("token").expect("auth");
    session.receive(json!({"type": "auth_success", "userId": "u1"}));
    let handle = session.subscribe_with("trades:active", json!({"scope": "active"}), json!({}));
    acknowledge(&mut session, &transport, "trades:active");
    session.receive(json!({
        "type": "USER_TRADES",
        "topic": "trades:active",
        "event": "USER_TRADES",
        "data": {
            "trades": [{"id": "t1", "status": "PENDING"}],
            "cursor": "c1",
            "nextCursor": "c2"
        },
    }));
    session.receive(json!({
        "type": "USER_TRADES_UPDATE",
        "topic": "trades:active",
        "event": "USER_TRADES_UPDATE",
        "data": {"trades": [{"id": "t2", "status": "ACTIVE"}]},
    }));
    session.flush_all();

    let batch = handle.next_batch().expect("batch");
    assert_eq!(
        batch.state,
        json!({
            "rows": [
                {"id": "t2", "status": "ACTIVE"},
                {"id": "t1", "status": "PENDING"}
            ],
            "cursor": "c1",
            "nextCursor": "c2",
            "prevCursor": null
        })
    );
}

#[test]
fn auto_page_metadata_patch_keeps_rows() {
    let (mut session, transport) = session(&["token:SOL:pair:holders"]);
    let handle = session.subscribe_with(
        "token:SOL:pair:holders",
        json!({"chain": "SOL", "address": "pair"}),
        json!({}),
    );
    acknowledge(&mut session, &transport, "token:SOL:pair:holders");
    session.receive(json!({
        "type": "TOKEN_HOLDERS",
        "topic": "token:SOL:pair:holders",
        "event": "TOKEN_HOLDERS",
        "data": {
            "holders": [{"address": "h1", "balanceToken": 1}],
            "cursor": "c1",
            "nextCursor": "c2"
        },
    }));
    session.receive(json!({
        "type": "TOKEN_HOLDERS_CHANGE",
        "topic": "token:SOL:pair:holders",
        "event": "TOKEN_HOLDERS_CHANGE",
        "data": {
            "holders": {"holderCount": 10},
            "distribution": {"top10Pct": 50}
        },
    }));
    session.flush_all();

    let batch = handle.next_batch().expect("batch");
    assert_eq!(
        batch.state,
        json!({
            "rows": [{"address": "h1", "balanceToken": 1}],
            "cursor": "c1",
            "nextCursor": "c2",
            "prevCursor": null,
            "holderCount": 10,
            "top10Pct": 50
        })
    );
    assert_eq!(handle.status(), SubscriptionStatus::Ready);
}
