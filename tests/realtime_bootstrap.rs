//! Snapshot bootstrap for fresh subscriptions.

use opendex::realtime::{
    bootstrap_token_swaps, ErrorCategory, ErrorCode, FakeTransport, ManualClock, RealtimeError,
    RealtimeSession, SessionOptions, SnapshotFetchContext, SnapshotSubscribeOptions,
    SubscriptionStatus, TokenSwapsFilterParams, TokenSwapsPathParams,
};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

const ADDRESS: &str = "So11111111111111111111111111111111111111112";

fn session() -> (RealtimeSession, FakeTransport) {
    let transport = FakeTransport::new();
    let handle = transport.clone();
    let options = SessionOptions::with_manual_clock(Box::new(transport), ManualClock::new())
        .with_standard_rules();
    (RealtimeSession::new(options).expect("session"), handle)
}

fn acknowledge(session: &mut RealtimeSession, transport: &FakeTransport) {
    let frame = transport.sent_frames().pop().expect("subscribe frame");
    session.receive(json!({
        "type": "subscribed",
        "topic": frame.get("topic").cloned().unwrap_or(Value::Null),
        "subId": "s-1",
        "requestId": frame.get("requestId").cloned().unwrap_or(Value::Null),
    }));
}

#[test]
fn subscribe_with_snapshot_seeds_and_replays() {
    let (mut session, transport) = session();
    let calls = Arc::new(Mutex::new(Vec::<String>::new()));
    let recorded = Arc::clone(&calls);
    let topic = format!("token:SOL:{ADDRESS}:swaps");
    let fetch = Arc::new(
        move |operation_id: Option<&str>,
              _params: &Value,
              context: &SnapshotFetchContext|
              -> Result<Value, RealtimeError> {
            recorded.lock().unwrap().push(format!(
                "{}:{}",
                operation_id.unwrap_or("-"),
                context.reason
            ));
            Ok(json!({"swaps": [{"id": "snap-1"}], "nextCursor": "n1"}))
        },
    );
    let handle = session.subscribe_with_snapshot(
        &topic,
        json!({"chain": "SOL", "address": ADDRESS}),
        json!({}),
        SnapshotSubscribeOptions::new(fetch),
    );

    acknowledge(&mut session, &transport);
    session.receive(json!({
        "type": "TOKEN_SWAPS",
        "topic": topic,
        "event": "TOKEN_SWAPS",
        "data": [{"id": "live-1"}],
    }));
    session.flush_all();

    assert_eq!(handle.status(), SubscriptionStatus::Ready);
    assert_eq!(calls.lock().unwrap().as_slice(), ["token_swaps:initial"]);
    let batch = handle.next_batch().expect("delivered batch");
    assert_eq!(batch.state, json!([{"id": "live-1"}, {"id": "snap-1"}]));
    assert!(session
        .protocol_events()
        .iter()
        .any(|event| event.get("type") == Some(&json!("bootstrap"))));
}

#[test]
fn bootstrap_uses_session_snapshot_provider() {
    let transport = FakeTransport::new();
    let fetch = Arc::new(
        |_operation_id: Option<&str>,
         _params: &Value,
         _context: &SnapshotFetchContext|
         -> Result<Value, RealtimeError> { Ok(json!({"swaps": [{"id": "snap-1"}]})) },
    );
    let options =
        SessionOptions::with_manual_clock(Box::new(transport.clone()), ManualClock::new())
            .with_standard_rules()
            .with_snapshot_provider(fetch);
    let mut session = RealtimeSession::new(options).expect("session");
    let handle = bootstrap_token_swaps(
        &mut session,
        TokenSwapsPathParams {
            chain: "SOL".into(),
            address: ADDRESS.into(),
        },
        TokenSwapsFilterParams::default(),
        SnapshotSubscribeOptions::default(),
    );

    acknowledge(&mut session, &transport);

    assert_eq!(handle.inner().status(), SubscriptionStatus::Ready);
    assert_eq!(handle.canonical_snapshot(), json!([{"id": "snap-1"}]));
}

#[test]
fn subscribe_with_snapshot_marks_fetch_failure() {
    let (mut session, transport) = session();
    let topic = format!("token:SOL:{ADDRESS}:swaps");
    let fetch = Arc::new(
        |_operation_id: Option<&str>,
         _params: &Value,
         _context: &SnapshotFetchContext|
         -> Result<Value, RealtimeError> {
            Err(
                RealtimeError::new(ErrorCategory::Resync, ErrorCode::SnapshotFailed)
                    .with_message("rest unavailable"),
            )
        },
    );
    let mut options = SnapshotSubscribeOptions::new(fetch);
    options.retries = Some(0);
    let handle = session.subscribe_with_snapshot(
        &topic,
        json!({"chain": "SOL", "address": ADDRESS}),
        json!({}),
        options,
    );

    acknowledge(&mut session, &transport);

    assert_eq!(handle.status(), SubscriptionStatus::Error);
    assert!(session
        .protocol_events()
        .iter()
        .any(|event| event.get("type") == Some(&json!("bootstrap-failed"))));
}

#[test]
fn generated_bootstrap_helper_seeds_through_the_typed_surface() {
    let (mut session, transport) = session();
    let topic = format!("token:SOL:{ADDRESS}:swaps");
    let fetch = Arc::new(
        |_operation_id: Option<&str>,
         _params: &Value,
         _context: &SnapshotFetchContext|
         -> Result<Value, RealtimeError> { Ok(json!({"swaps": [{"id": "snap-1"}]})) },
    );
    let handle = bootstrap_token_swaps(
        &mut session,
        TokenSwapsPathParams {
            chain: "SOL".into(),
            address: ADDRESS.into(),
        },
        TokenSwapsFilterParams {
            side: Some("BUY".into()),
            ..Default::default()
        },
        SnapshotSubscribeOptions::new(fetch),
    );

    acknowledge(&mut session, &transport);
    session.receive(json!({
        "type": "TOKEN_SWAPS",
        "topic": topic,
        "event": "TOKEN_SWAPS",
        "data": [{"id": "live-1"}],
    }));
    session.flush_all();

    let batch = handle.inner().next_batch().expect("delivered batch");
    assert_eq!(batch.state, json!([{"id": "live-1"}, {"id": "snap-1"}]));
}

#[test]
fn reconnect_re_seeds_a_bootstrapped_subscription() {
    let transport = FakeTransport::new();
    let mut options =
        SessionOptions::with_manual_clock(Box::new(transport.clone()), ManualClock::new())
            .with_standard_rules();
    options.config.reconnect_delay_ms = 0;
    let mut session = RealtimeSession::new(options).expect("session");
    let topic = format!("token:SOL:{ADDRESS}:swaps");
    let calls = Arc::new(Mutex::new(Vec::<String>::new()));
    let recorded = Arc::clone(&calls);
    let fetch = Arc::new(
        move |_operation_id: Option<&str>,
              _params: &Value,
              context: &SnapshotFetchContext|
              -> Result<Value, RealtimeError> {
            let mut calls = recorded.lock().unwrap();
            calls.push(context.reason.clone());
            Ok(json!({"swaps": [{"id": format!("snap-{}", calls.len())}]}))
        },
    );
    let handle = session.subscribe_with_snapshot(
        &topic,
        json!({"chain": "SOL", "address": ADDRESS}),
        json!({}),
        SnapshotSubscribeOptions::new(fetch),
    );
    acknowledge(&mut session, &transport);
    assert_eq!(handle.status(), SubscriptionStatus::Ready);

    session.transport_close(1006, "network");
    session.advance_time(0);
    let frames = transport.sent_frames();
    let reconnect = frames.last().expect("reconnect subscribe");
    session.receive(json!({
        "type": "subscribed",
        "topic": topic,
        "subId": "s-2",
        "requestId": reconnect.get("requestId").cloned().unwrap_or_default(),
    }));

    assert_eq!(calls.lock().unwrap().as_slice(), ["initial", "reconnect"]);
    assert_eq!(handle.canonical_snapshot(), json!([{"id": "snap-2"}]));
}

#[test]
fn subscribe_with_snapshot_seeds_timeseries() {
    let (mut session, transport) = session();
    let topic = format!("token:SOL:{ADDRESS}:candle:1m:price");
    let fetch = Arc::new(
        |_operation_id: Option<&str>,
         _params: &Value,
         _context: &SnapshotFetchContext|
         -> Result<Value, RealtimeError> {
            Ok(json!({"candles": [{"time": 1, "close": 2}]}))
        },
    );
    let handle = session.subscribe_with_snapshot(
        &topic,
        json!({"chain": "SOL", "address": ADDRESS, "timeframe": "1m", "mode": "price"}),
        json!({}),
        SnapshotSubscribeOptions::new(fetch),
    );

    acknowledge(&mut session, &transport);
    session.receive(json!({
        "type": "TOKEN_CANDLE",
        "topic": topic,
        "event": "TOKEN_CANDLE",
        "data": {"candles": [{"time": 2, "close": 3}]},
    }));
    session.flush_all();

    let batch = handle.next_batch().expect("delivered batch");
    assert_eq!(
        batch.state,
        json!([{"time": 1, "close": 2}, {"time": 2, "close": 3}])
    );
}
