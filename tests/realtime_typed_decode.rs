//! Typed decoding for generated event payloads.

use opendex::realtime::{
    FakeTransport, ManualClock, PegPricesEvent, RealtimeEvent, RealtimeSession,
    ScannerTokensWindowEvent, SessionOptions, Subscription,
};
use serde_json::json;

fn session() -> (RealtimeSession, FakeTransport) {
    let transport = FakeTransport::new();
    let handle = transport.clone();
    let options = SessionOptions::with_manual_clock(Box::new(transport), ManualClock::new());
    (RealtimeSession::new(options).expect("session"), handle)
}

fn subscribe(session: &mut RealtimeSession, topic: &str) -> Subscription {
    let handle = session.subscribe(topic);
    let request_id = handle.request_id().expect("subscribe request id");
    session.receive(json!({
        "type": "subscribed",
        "topic": topic,
        "subId": format!("sub-{topic}"),
        "requestId": request_id,
    }));
    handle
}

#[test]
fn decodes_scanner_tokens_window_events_from_frames() {
    let (mut session, _transport) = session();
    let handle = subscribe(&mut session, "scanner:tokens");

    session.receive(json!({
        "type": "SCANNER_TOKENS",
        "topic": "scanner:tokens",
        "event": "SCANNER_TOKENS",
        "eventType": "snapshot",
        "data": {
            "tokens": [{
                "chain": "SOL",
                "pairAddress": "pair-1",
                "tokenAddress": "token-1",
                "tokenSymbol": "BONK",
                "priceUsd": 0.00001234,
                "priceUsdStr": "0.00001234",
                "sparkline": [{"value": 0.000012, "valueStr": "0.000012"}],
            }],
            "cursor": "c1",
            "nextCursor": "c2",
        },
        "meta": {"windowId": "w1", "endCursor": "c2"},
    }));

    let typed = handle
        .events()
        .next_typed::<ScannerTokensWindowEvent>()
        .expect("one scanner event")
        .expect("scanner event decodes");
    match typed {
        ScannerTokensWindowEvent::ScannerTokens(data) => {
            assert_eq!(data.tokens.len(), 1);
            assert_eq!(data.tokens[0].chain, "SOL");
            assert_eq!(data.tokens[0].pair_address, "pair-1");
            // The snapshot contract no longer carries cursor fields; paging is
            // tracked by rule state.
        }
        ScannerTokensWindowEvent::ScannerUpdate(_) => panic!("expected SCANNER_TOKENS"),
    }
}

#[test]
fn decodes_peg_prices_events_from_frames() {
    let (mut session, _transport) = session();
    let handle = subscribe(&mut session, "peg-prices");

    session.receive(json!({
        "type": "PEG_PRICES",
        "topic": "peg-prices",
        "event": "PEG_PRICES",
        "data": {
            "prices": {
                "SOL": {
                    "priceUsd": 123.45,
                    "priceUsdStr": "123.45",
                    "sourceGeneration": 7,
                    "sourceTimestampMs": 1_700_000_000_000i64,
                }
            }
        },
    }));

    let event = handle.next_event().expect("one peg event");
    assert_eq!(event.topic.as_deref(), Some("peg-prices"));
    let typed = event.decode::<PegPricesEvent>().expect("peg event decodes");
    match typed {
        PegPricesEvent::PegPrices(data) => {
            let sol = data.prices.get("SOL").expect("SOL price");
            assert_eq!(sol.price_usd, 123.45);
            assert_eq!(sol.price_usd_str, "123.45");
            assert_eq!(sol.source_generation, Some(7));
        }
    }
}

#[test]
fn decode_uses_the_original_frame() {
    let raw = json!({
        "type": "PEG_PRICES",
        "topic": "peg-prices",
        "event": "PEG_PRICES",
        "data": {"prices": {"BTC": {"priceUsd": 1.0}}},
    });
    let event = RealtimeEvent::from_frame(raw.as_object().expect("frame object"));
    let decoded = event.decode::<PegPricesEvent>().expect("decode");
    assert!(matches!(decoded, PegPricesEvent::PegPrices(_)));
}
