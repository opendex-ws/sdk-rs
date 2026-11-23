//! Generated helpers for standard and non-standard topics.
//!
//! Run:
//!   cargo run --example typed_topics

use opendex::realtime::{
    subscribe_page_terminal, subscribe_scanner_tokens, subscribe_token_candle, FakeTransport,
    PageTerminalPathParams, RealtimeSession, ScannerTokensSubscriptionParams, SessionOptions,
    TerminalPageRequest, TokenCandlePathParams, TokenCandleSubscriptionParams,
};

fn main() {
    let transport = FakeTransport::new();
    let options = SessionOptions::new(Box::new(transport)).with_standard_rules();
    let mut session = RealtimeSession::new(options).expect("session");

    let scanner = subscribe_scanner_tokens(
        &mut session,
        ScannerTokensSubscriptionParams {
            view: Some("new".into()),
            time_frame: Some("1H".into()),
            ..Default::default()
        },
    );

    let address = "So11111111111111111111111111111111111111112";
    let candles = subscribe_token_candle(
        &mut session,
        TokenCandlePathParams {
            chain: "SOL".into(),
            address: address.into(),
            timeframe: "1m".into(),
            mode: "price".into(),
        },
        TokenCandleSubscriptionParams::default(),
    );

    let terminal = subscribe_page_terminal(
        &mut session,
        PageTerminalPathParams {
            chain: "SOL".into(),
            address: address.into(),
        },
        TerminalPageRequest::default(),
    );

    println!(
        "scanner topic {} params {:?}",
        scanner.topic(),
        scanner.inner().params()
    );
    println!(
        "candles topic {} params {:?}",
        candles.topic(),
        candles.inner().params()
    );
    println!(
        "terminal topic {} params {:?}",
        terminal.topic(),
        terminal.inner().params()
    );
    println!("terminal key {:?}", terminal.inner().key_params());
    session.close();
}
