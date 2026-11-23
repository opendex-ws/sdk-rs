//! Cross-language realtime benchmark + fuzz smoke for Rust.
//!
//! Run:
//!   cargo run --release --example realtime_bench

use opendex::realtime::{
    subscribe_scanner_tokens, FakeTransport, ManualClock, RealtimeSession,
    ScannerTokensSubscriptionParams, SessionOptions,
};
use serde_json::{json, Value};
use std::env;
use std::time::Instant;

const ROWS: usize = 20;

fn rows(tick: usize) -> Vec<Value> {
    (0..ROWS)
        .map(|index| {
            json!({
                "chain": "SOL",
                "tokenAddress": format!("bench-{tick}-{index}"),
                "pairAddress": "So11111111111111111111111111111111111111112",
            })
        })
        .collect()
}

fn main() {
    let events = env::var("BENCH_N")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(20_000);
    let transport = FakeTransport::new();
    let options =
        SessionOptions::with_manual_clock(Box::new(transport.clone()), ManualClock::new())
            .with_standard_rules();
    let mut session = RealtimeSession::new(options).expect("session");
    session.connect().expect("connect");
    let handle = subscribe_scanner_tokens(&mut session, ScannerTokensSubscriptionParams::default());
    let request_id = handle.inner().request_id().expect("subscribe request");
    session.receive(json!({
        "type": "subscribed",
        "topic": "scanner:tokens",
        "subId": "bench",
        "requestId": request_id,
    }));

    let start = Instant::now();
    for tick in 0..events {
        session.receive(json!({
            "type": "SCANNER_UPDATE",
            "topic": "scanner:tokens",
            "event": "SCANNER_UPDATE",
            "data": {"tokens": rows(tick)},
        }));
        if tick % 32 == 31 {
            session.flush_all();
        }
    }
    session.flush_all();
    let elapsed = start.elapsed();
    println!(
        "RESULT {}",
        json!({
            "language": "rust",
            "events": events,
            "rows": events * ROWS,
            "ms": elapsed.as_secs_f64() * 1000.0,
            "eventsPerSec": events as f64 / elapsed.as_secs_f64(),
            "snapshotRows": if handle.inner().canonical_snapshot().is_array() { "array" } else { "object" },
        })
    );

    let mut fuzz_frames = 0usize;
    for seed in 0..2000usize {
        let event = if seed % 3 == 0 {
            "SCANNER_UPDATE"
        } else {
            "SCANNER_TOKENS"
        };
        let data = if seed % 2 == 0 {
            json!({"tokens": rows(seed)})
        } else {
            json!({"nested": {"value": seed, "list": [seed]}})
        };
        session.receive(json!({
            "type": event,
            "topic": "scanner:tokens",
            "event": event,
            "data": data,
        }));
        session.flush_all();
        fuzz_frames += 1;
    }
    println!(
        "FUZZ {}",
        json!({"language": "rust", "frames": fuzz_frames})
    );
    session.close();
}
