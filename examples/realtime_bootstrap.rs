//! Fetch a REST snapshot, subscribe, and reduce live events on top of it.
//!
//! Run:
//!   cargo run --example bootstrap

use opendex::realtime::{
    bootstrap_token_swaps, FakeTransport, ManualClock, RealtimeError, RealtimeSession,
    SessionOptions, SnapshotFetchContext, SnapshotSubscribeOptions, TokenSwapsFilterParams,
    TokenSwapsPathParams,
};
use serde_json::{json, Value};
use std::sync::Arc;

fn main() {
    let address = "So11111111111111111111111111111111111111112";
    let topic = format!("token:SOL:{address}:swaps");
    let transport = FakeTransport::new();

    // One REST fetch for every snapshot-backed topic. Per-call options can
    // override this when a topic needs a different client.
    let fetch = Arc::new(
        move |operation_id: Option<&str>,
              snapshot_params: &Value,
              context: &SnapshotFetchContext|
              -> Result<Value, RealtimeError> {
            println!(
                "fetching {} {} {}",
                operation_id.unwrap_or("-"),
                snapshot_params,
                context.reason
            );
            // Replace this with the generated REST client. The token_swaps
            // rule maps `{swaps}` through its snapshotSelect.
            Ok(json!({
                "swaps": [{"id": "snapshot-1"}, {"id": "snapshot-2"}],
                "nextCursor": "cursor-1"
            }))
        },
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
            address: address.into(),
        },
        TokenSwapsFilterParams {
            side: Some("BUY".into()),
            min_usd: Some("100".into()),
            ..Default::default()
        },
        SnapshotSubscribeOptions::default(),
    );

    // Acknowledge the subscribe and deliver one live event. The bootstrap
    // buffers it and replays it after the snapshot is applied.
    let subscribe = transport.sent_frames().pop().expect("subscribe frame");
    session.receive(json!({
        "type": "subscribed",
        "topic": subscribe.get("topic").cloned().unwrap_or_default(),
        "subId": "swaps-1",
        "requestId": subscribe.get("requestId").cloned().unwrap_or_default(),
    }));
    session.receive(json!({
        "type": "TOKEN_SWAPS",
        "topic": topic,
        "event": "TOKEN_SWAPS",
        "data": [{"id": "live-1"}],
    }));
    session.flush_all();

    let batch = handle.inner().next_batch().expect("delivered batch");
    println!("seeded + live {}", batch.state);
    println!("canonical {}", handle.canonical_snapshot());
    session.close();
}
