use opendex::realtime::{
    subscribe_page_terminal, subscribe_peg_prices, subscribe_scanner_tokens,
    subscribe_token_candle, subscribe_token_holders, subscribe_token_swaps,
    subscribe_watchlist_wallets, FakeTransport, LivecursorWindowParams, PegPricesTopicEvent,
    RealtimeSession, ScannerTokensSubscriptionParams, SessionOptions, TokenCandlePathParams,
    TokenCandleSubscriptionParams, TokenHoldersPathParams, TokenSwapsFilterParams,
    TokenSwapsPathParams, WatchlistLivecursorParams,
};
use serde_json::json;

fn session() -> (RealtimeSession, FakeTransport) {
    let transport = FakeTransport::new();
    let session =
        RealtimeSession::new(SessionOptions::new(Box::new(transport.clone()))).expect("session");
    (session, transport)
}

#[test]
fn generated_helpers_cover_standard_and_non_standard_topics() {
    let (mut session, transport) = session();

    subscribe_peg_prices(&mut session, Default::default());
    subscribe_scanner_tokens(
        &mut session,
        ScannerTokensSubscriptionParams {
            view: Some("new".into()),
            time_frame: Some("1H".into()),
            ..Default::default()
        },
    );
    subscribe_token_candle(
        &mut session,
        TokenCandlePathParams {
            chain: "SOL".into(),
            address: "pair".into(),
            timeframe: "1m".into(),
            mode: "price".into(),
        },
        TokenCandleSubscriptionParams::default(),
    );
    subscribe_token_swaps(
        &mut session,
        TokenSwapsPathParams {
            chain: "SOL".into(),
            address: "pair".into(),
        },
        TokenSwapsFilterParams {
            side: Some("BUY".into()),
            min_usd: Some("100".into()),
            ..Default::default()
        },
    );
    subscribe_token_holders(
        &mut session,
        TokenHoldersPathParams {
            chain: "SOL".into(),
            address: "pair".into(),
        },
        LivecursorWindowParams {
            end_cursor: Some("c1".into()),
            ..Default::default()
        },
    );
    subscribe_watchlist_wallets(
        &mut session,
        WatchlistLivecursorParams {
            end_cursor: Some("c2".into()),
            ..Default::default()
        },
    );
    subscribe_page_terminal(
        &mut session,
        opendex::realtime::PageTerminalPathParams {
            chain: "SOL".into(),
            address: "pair".into(),
        },
        opendex::realtime::TerminalPageRequest::default(),
    );

    let frames = transport.sent_frames();
    assert_eq!(frames.len(), 7);
    assert_eq!(frames[2]["topic"], json!("token:SOL:pair:candle:1m:price"));
    assert_eq!(frames[2]["params"], json!({}));
    assert_eq!(frames[3]["topic"], json!("token:SOL:pair:swaps"));
    assert_eq!(frames[3]["params"]["side"], json!("BUY"));
    assert!(frames[3]["params"].get("chain").is_none());
    assert_eq!(frames[4]["params"]["endCursor"], json!("c1"));
    assert_eq!(frames[5]["topic"], json!("watchlist:wallets"));
    assert_eq!(frames[6]["topic"], json!("page:terminal:SOL:pair"));
}

#[test]
fn typed_subscription_decodes_topic_events() {
    let (mut session, transport) = session();
    let handle = subscribe_peg_prices(&mut session, Default::default());
    let request_id = handle.inner().request_id().expect("request id");
    session.receive(json!({
        "type": "subscribed",
        "topic": "peg-prices",
        "subId": "s-peg",
        "requestId": request_id,
    }));
    session.receive(json!({
        "type": "PEG_PRICES",
        "topic": "peg-prices",
        "event": "PEG_PRICES",
        "data": {"prices": {"SOL": {"priceUsd": 1.0, "priceUsdStr": "1.00"}}},
    }));

    let event = handle.next_typed().expect("event").expect("decode");
    match event {
        PegPricesTopicEvent::PegPrices(data) => {
            assert_eq!(data.prices.get("SOL").expect("SOL").price_usd, 1.0);
        }
    }
    assert_eq!(handle.topic(), "peg-prices");
    assert_eq!(transport.sent_frames().len(), 1);
}

#[test]
fn cursor_change_reuses_subscription_and_updates_params() {
    let (mut session, transport) = session();
    let first = subscribe_scanner_tokens(
        &mut session,
        ScannerTokensSubscriptionParams {
            view: Some("new".into()),
            end_cursor: Some("c1".into()),
            ..Default::default()
        },
    );
    let request_id = first.inner().request_id().expect("request id");
    session.receive(json!({
        "type": "subscribed",
        "topic": "scanner:tokens",
        "subId": "s1",
        "requestId": request_id,
    }));

    let second = subscribe_scanner_tokens(
        &mut session,
        ScannerTokensSubscriptionParams {
            view: Some("new".into()),
            end_cursor: Some("c2".into()),
            ..Default::default()
        },
    );
    assert_eq!(second.inner().sub_id().as_deref(), Some("s1"));
    let frames = transport.sent_frames();
    assert_eq!(
        frames.last().expect("frame")["type"],
        json!("update_params")
    );
    assert_eq!(
        frames.last().expect("frame")["params"]["endCursor"],
        json!("c2")
    );
}
