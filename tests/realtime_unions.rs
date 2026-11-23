use opendex::realtime::BuyStrategy;
use serde_json::json;

#[test]
fn decodes_discriminated_union_by_tag() {
    let decoded: BuyStrategy = serde_json::from_value(json!({
        "type": "DIP",
        "dipPct": 5.0,
    }))
    .expect("decode BuyStrategy");

    match decoded {
        BuyStrategy::Dip { dip_pct } => assert_eq!(dip_pct, 5.0),
        other => panic!("unexpected variant {other:?}"),
    }
}

#[test]
fn rejects_unknown_discriminator() {
    let result: Result<BuyStrategy, _> = serde_json::from_value(json!({"type": "NOPE"}));
    assert!(result.is_err());
}
