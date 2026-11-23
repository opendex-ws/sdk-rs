//! The generated standard rule pack must match `ir/live-rules.json` exactly.

use opendex::realtime::standard_rules;
use serde_json::Value;

#[test]
fn generated_pack_matches_source_json() {
    let source: Value =
        serde_json::from_str(include_str!("../../../ir/live-rules.json")).expect("source JSON");
    let generated = serde_json::to_value(standard_rules()).expect("serialize generated rules");
    assert_eq!(generated, source);
}

#[test]
fn generated_pack_has_the_expected_ids() {
    let rules = standard_rules();
    let ids: Vec<String> = rules.iter().map(|rule| rule.id.clone()).collect();
    for expected in [
        "peg_prices",
        "scanner_tokens_window",
        "token_candles",
        "token_swaps",
        "token_holders",
        "watchlist_feed",
    ] {
        assert!(
            ids.iter().any(|id| id == expected),
            "missing rule {expected}"
        );
    }
    assert!(
        ids.iter().any(|id| id.starts_with("auto_")),
        "missing generated baseline rules"
    );
    let mut unique = ids.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), ids.len(), "duplicate rule ids");
}
