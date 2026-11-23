//! Unit tests for the standard live reducers.

use opendex::realtime::{
    apply_rule_event, canonical_rule_state, standard_rules, Frame, LiveRule, StateKind,
};
use serde_json::{json, Value};

fn frame(value: Value) -> Frame {
    value.as_object().expect("frame object").clone()
}

fn rule(id: &str) -> LiveRule {
    standard_rules()
        .into_iter()
        .find(|rule| rule.id == id)
        .unwrap_or_else(|| panic!("missing standard rule {id}"))
}

#[test]
fn peg_prices_replaces_single_state() {
    let rule = rule("peg_prices");
    assert_eq!(rule.state.kind, StateKind::Single);
    let applied = apply_rule_event(
        &Value::Null,
        Some(&rule),
        &frame(json!({
            "event": "PEG_PRICES",
            "data": {"prices": {"SOL": "1.00", "USDC": "1.0001"}},
        })),
    );
    assert_eq!(applied.rejected, 0);
    assert_eq!(applied.state, json!({"SOL": "1.00", "USDC": "1.0001"}));
}

#[test]
fn scanner_snapshot_then_upsert() {
    let rule = rule("scanner_tokens_window");
    let initial = opendex::realtime::canonical::empty_state(Some("page"));

    let snapshot = apply_rule_event(
        &initial,
        Some(&rule),
        &frame(json!({
            "event": "SCANNER_TOKENS",
            "data": {
                "tokens": [
                    {"chain": "SOL", "pairAddress": "A"},
                    {"chain": "SOL", "pairAddress": "B"}
                ],
                "cursor": "c1",
                "nextCursor": "c2"
            }
        })),
    );
    assert_eq!(snapshot.rejected, 0);
    assert_eq!(snapshot.state["cursor"], json!("c1"));
    assert_eq!(snapshot.state["nextCursor"], json!("c2"));
    assert_eq!(snapshot.state["prevCursor"], Value::Null);
    assert_eq!(snapshot.state["rows"].as_array().unwrap().len(), 2);

    let updated = apply_rule_event(
        &snapshot.state,
        Some(&rule),
        &frame(json!({
            "event": "SCANNER_UPDATE",
            "data": {"tokens": [{"chain": "SOL", "pairAddress": "B", "volume": "2"}]}
        })),
    );
    assert_eq!(updated.rejected, 0);
    let rows = updated.state["rows"].as_array().unwrap();
    assert_eq!(rows[0], json!({"chain": "SOL", "pairAddress": "A"}));
    assert_eq!(
        rows[1],
        json!({"chain": "SOL", "pairAddress": "B", "volume": "2"})
    );
    // Cursors are untouched by upserts.
    assert_eq!(updated.state["cursor"], json!("c1"));
    assert_eq!(updated.state["nextCursor"], json!("c2"));
}

#[test]
fn candles_upsert_in_time_order() {
    let rule = rule("token_candles");
    let mut state = Value::Array(vec![]);

    let first = apply_rule_event(
        &state,
        Some(&rule),
        &frame(json!({
            "event": "TOKEN_CANDLE",
            "data": {"candles": [
                {"time": 300, "close": "3"},
                {"time": 100, "close": "1"}
            ]}
        })),
    );
    assert_eq!(first.rejected, 0);
    state = first.state;

    let second = apply_rule_event(
        &state,
        Some(&rule),
        &frame(json!({
            "event": "TOKEN_CANDLE",
            "data": {"candles": [
                {"time": 200, "close": "2"},
                {"time": 100, "close": "1b"}
            ]}
        })),
    );
    state = second.state;
    let rows = state.as_array().unwrap();
    let times: Vec<i64> = rows
        .iter()
        .map(|row| row["time"].as_i64().unwrap())
        .collect();
    assert_eq!(times, vec![100, 200, 300]);
    assert_eq!(rows[0]["close"], json!("1b"));

    // Deltas may arrive out of order; canonical state is always ascending.
    let canonical = canonical_rule_state(&state, Some(&rule));
    let times: Vec<i64> = canonical
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["time"].as_i64().unwrap())
        .collect();
    assert_eq!(times, vec![100, 200, 300]);
}

#[test]
fn swaps_prepend_and_dedupe() {
    let rule = rule("token_swaps");
    let state = apply_rule_event(
        &Value::Array(vec![]),
        Some(&rule),
        &frame(json!({
            "event": "TOKEN_SWAPS",
            "data": [{"id": "s1"}, {"id": "s2"}]
        })),
    )
    .state;
    assert_eq!(state, json!([{"id": "s1"}, {"id": "s2"}]));

    let prepended = apply_rule_event(
        &state,
        Some(&rule),
        &frame(json!({
            "event": "TOKEN_SWAPS",
            "data": [{"id": "s3"}, {"id": "s4"}]
        })),
    )
    .state;
    assert_eq!(
        prepended,
        json!([{"id": "s3"}, {"id": "s4"}, {"id": "s1"}, {"id": "s2"}])
    );

    // Re-seeing an existing swap removes it first and re-prepends it once.
    let deduped = apply_rule_event(
        &prepended,
        Some(&rule),
        &frame(json!({
            "event": "TOKEN_SWAPS",
            "data": [{"id": "s2"}]
        })),
    )
    .state;
    assert_eq!(
        deduped,
        json!([{"id": "s2"}, {"id": "s3"}, {"id": "s4"}, {"id": "s1"}])
    );
}

#[test]
fn watchlist_upsert_and_canonical_order() {
    let rule = rule("watchlist_feed");
    let state = apply_rule_event(
        &Value::Array(vec![]),
        Some(&rule),
        &frame(json!({
            "event": "WATCHLIST_FEED",
            "data": {"items": [{"id": "a", "note": 1}, {"id": "b", "note": 1}]}
        })),
    )
    .state;
    assert_eq!(
        state,
        json!([{"id": "a", "note": 1}, {"id": "b", "note": 1}])
    );

    let updated = apply_rule_event(
        &state,
        Some(&rule),
        &frame(json!({
            "event": "WATCHLIST_UPDATE",
            "data": {"id": "b", "note": 2}
        })),
    )
    .state;
    assert_eq!(
        updated,
        json!([{"id": "a", "note": 1}, {"id": "b", "note": 2}])
    );

    let inserted = apply_rule_event(
        &updated,
        Some(&rule),
        &frame(json!({
            "event": "WATCHLIST_CALL",
            "data": {"id": "c", "note": 3}
        })),
    )
    .state;
    assert_eq!(inserted.as_array().unwrap()[0]["id"], json!("c"));

    let canonical = canonical_rule_state(&inserted, Some(&rule));
    assert_eq!(
        canonical,
        json!([
            {"id": "a", "note": 1},
            {"id": "b", "note": 2},
            {"id": "c", "note": 3}
        ])
    );
}
