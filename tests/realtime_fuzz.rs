use opendex::realtime::{FakeTransport, ManualClock, RealtimeSession, SessionOptions};
use serde_json::json;

fn next(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state
}

#[test]
fn arbitrary_frames_do_not_panic() {
    let transport = FakeTransport::new();
    let options = SessionOptions::with_manual_clock(Box::new(transport), ManualClock::new())
        .with_standard_rules();
    let mut session = RealtimeSession::new(options).expect("session");
    session.connect().expect("connect");

    let mut state = 7u64;
    for index in 0..2_000 {
        let kind = next(&mut state) % 5;
        let frame = match kind {
            0 => json!({"type": "ping", "nested": {"value": index, "list": [index, null]}}),
            1 => json!({
                "type": "SCANNER_UPDATE",
                "topic": "scanner:tokens",
                "event": "SCANNER_UPDATE",
                "data": {"tokens": []},
            }),
            2 => json!({"type": "unknown", "topic": "scanner:tokens", "data": "x"}),
            3 => json!({"type": 42, "topic": null}),
            _ => json!({"topic": "scanner:tokens", "event": "TOKEN_SWAPS", "data": [index]}),
        };
        session.receive(frame);
        session.flush_all();
    }
    assert!(!session.diagnostics().protocol_version.is_empty());
    session.close();
}
