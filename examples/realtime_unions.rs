//! Discriminated union ergonomics.
//!
//! Run:
//!   cargo run --example unions

use opendex::realtime::{BuyStrategy, WatchlistCallSource};
use serde_json::json;

fn describe_strategy(strategy: BuyStrategy) {
    match strategy {
        BuyStrategy::Market {} => println!("market buy"),
        BuyStrategy::Dip { dip_pct } => println!("buy on {dip_pct}% dip"),
        BuyStrategy::Limit { price_usd } => println!("limit at {price_usd}"),
    }
}

fn main() {
    let strategy: BuyStrategy =
        serde_json::from_value(json!({"type": "DIP", "dipPct": 5.0})).expect("strategy");
    describe_strategy(strategy);

    let source: WatchlistCallSource = serde_json::from_value(json!({
        "type": "WALLET",
        "id": "wallet-1",
        "name": "Smart money",
        "photoId": null,
        "chain": "SOL",
        "walletAddress": "wallet-1"
    }))
    .expect("source");

    match source {
        WatchlistCallSource::Wallet { wallet_address, .. } => {
            println!("wallet source {wallet_address}");
        }
        WatchlistCallSource::Integration { .. } => println!("integration source"),
        WatchlistCallSource::Caller { .. } => println!("caller source"),
        WatchlistCallSource::Tg { .. } => println!("telegram source"),
        WatchlistCallSource::List { .. } => println!("list source"),
    }
}
