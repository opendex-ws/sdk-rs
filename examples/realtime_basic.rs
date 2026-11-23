//! Basic offline example.
//!
//! Run:
//!   cargo run --example basic

use opendex::realtime::{
    subscribe_peg_prices, FakeTransport, ManualClock, PegPricesTopicEvent, RealtimeSession,
    SessionOptions,
};
use serde_json::json;

fn main() {
    let transport = FakeTransport::new();
    let options =
        SessionOptions::with_manual_clock(Box::new(transport.clone()), ManualClock::new())
            .with_standard_rules();
    let mut session = RealtimeSession::new(options).expect("session");

    let handle = subscribe_peg_prices(&mut session, Default::default());
    let request_id = handle.inner().request_id().expect("subscribe requestId");

    session.receive(json!({
        "type": "subscribed",
        "topic": "peg-prices",
        "subId": "peg-1",
        "requestId": request_id,
    }));
    session.receive(json!({
        "type": "PEG_PRICES",
        "topic": "peg-prices",
        "event": "PEG_PRICES",
        "data": {
            "prices": {
                "SOL": {"priceUsd": 123.45, "priceUsdStr": "123.45"},
                "RH": {"priceUsd": 1.01, "priceUsdStr": "1.01"}
            }
        }
    }));

    let event = handle
        .next_typed()
        .expect("one event")
        .expect("peg prices decode");
    match event {
        PegPricesTopicEvent::PegPrices(data) => {
            println!(
                "SOL {} RH {}",
                data.prices["SOL"].price_usd_str, data.prices["RH"].price_usd_str
            );
        }
    }

    println!("managed state {:?}", handle.canonical_snapshot());
    println!("topic {}", handle.topic());
    session.close();
}
