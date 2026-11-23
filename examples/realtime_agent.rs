//! End-to-end agent example.
//!
//! This is the flow a market-making bot, portfolio agent, or signed-in user
//! would run:
//!
//! 1. create one combined REST + realtime SDK
//! 2. read the authenticated profile, wallets, and affiliate balances
//! 3. paginate the scanner and choose a token to watch
//! 4. subscribe to scanner and token-swap topics over WebSocket
//! 5. bootstrap swaps from REST, then merge live events
//! 6. prepare an exact-decimal withdrawal without broadcasting it
//!
//! Required environment:
//!
//! ```text
//! OPENDEX_BASE_URL   REST base URL
//! OPENDEX_TOKEN      JWT used by REST and the WebSocket
//! OPENDEX_WS_URL     ws:// WebSocket URL
//! ```
//!
//! Optional:
//!
//! ```text
//! OPENDEX_API_KEY, OPENDEX_RUN_SECONDS (default 15)
//! OPENDEX_WITHDRAW_ADDRESS, OPENDEX_WITHDRAW_AMOUNT, OPENDEX_WITHDRAW_CHAIN
//! OPENDEX_CONFIRM_WITHDRAWAL=1, OPENDEX_WITHDRAW_SIGNATURE
//! ```
//!
//! Run:
//!
//! ```sh
//! cargo run --features websocket --example realtime_agent
//! ```
//!
//! The built-in transport currently supports `ws://`; production `wss://`
//! requires a TLS-enabled transport adapter.

use opendex::api::types::{
    Chain, ScannerTokensRequest, ScannerView as ApiScannerView, TimeFrame as ApiTimeFrame,
    WalletWithdrawConfirmRequest, WalletWithdrawOwnerProof, WalletWithdrawOwnerProofKind,
};
use opendex::realtime::{
    bootstrap_token_swaps, subscribe_scanner_tokens, AuthReason, InboundMessage, InboundReceiver,
    RealtimeError, RealtimeSession, ScannerTokensSubscriptionParams, ScannerTokensTopicEvent,
    SubscriptionStatus, TokenProvider, TokenSwapsFilterParams, TokenSwapsPathParams,
    TokenSwapsTopicEvent, WebSocketTransport,
};
use opendex::sdk::OpenDexSdk;
use opendex::withdrawals::ExactWalletWithdrawRequest;
use std::env;
use std::sync::Arc;
use std::time::{Duration, Instant};

struct TokenStore(String);

impl TokenProvider for TokenStore {
    fn token(&self, reason: AuthReason) -> Result<Option<String>, RealtimeError> {
        println!("token requested for {}", reason.as_str());
        Ok(Some(self.0.clone()))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base_url = require_env("OPENDEX_BASE_URL")?;
    let token = require_env("OPENDEX_TOKEN")?;
    let ws_url = require_env("OPENDEX_WS_URL")?;
    if ws_url.starts_with("wss://") {
        return Err(
            "the built-in Rust transport supports ws:// only; use a TLS adapter for wss://".into(),
        );
    }

    let sdk = OpenDexSdk::new(
        base_url,
        token.clone(),
        env::var("OPENDEX_API_KEY").unwrap_or_default(),
    )?;
    read_portfolio(&sdk).await?;
    let (chain, address) = read_scanner(&sdk).await?;
    run_realtime(&sdk, token, &ws_url, &chain, &address)?;
    prepare_withdrawal(&sdk).await?;
    Ok(())
}

fn require_env(name: &str) -> Result<String, Box<dyn std::error::Error>> {
    env::var(name).map_err(|_| format!("set {name} before running the agent example").into())
}

async fn read_portfolio(sdk: &OpenDexSdk) -> Result<(), Box<dyn std::error::Error>> {
    let profile = sdk.rest.user_v2.user_get_profile(None).await?;
    println!(
        "profile {} ({}) level={} trades={} pnl={}",
        profile.username,
        profile.id,
        profile.level,
        profile.total_trades,
        profile.total_pnl_usd_str
    );

    let wallets = sdk.rest.user_v2.user_get_wallets(None).await?;
    println!("portfolio total=${}", wallets.total_assets_usd);
    for (chain, wallet) in &wallets.app_wallets {
        println!(
            "  {chain} managed={} assets={} value=${}",
            wallet.address.0,
            wallet.assets.len(),
            wallet.total_value_usd
        );
    }

    let affiliate = sdk
        .rest
        .referral_v2
        .referral_withdrawal_summary(None)
        .await?;
    println!(
        "affiliate {} recipient={} SOL={} USDC={}",
        affiliate.status,
        affiliate.recipient,
        affiliate.sol.available_display,
        affiliate.usdc.available_display
    );
    Ok(())
}

async fn read_scanner(sdk: &OpenDexSdk) -> Result<(String, String), Box<dyn std::error::Error>> {
    let tokens = sdk
        .rest
        .scanner_v2
        .scanner_tokens_all(
            &ScannerTokensRequest {
                view: Some(ApiScannerView::New),
                time_frame: Some(ApiTimeFrame::OneH),
                ..Default::default()
            },
            None,
        )
        .await?;
    if tokens.is_empty() {
        return Err("scanner returned no tokens".into());
    }
    let target = tokens
        .iter()
        .find(|token| {
            matches!(
                token.token_snapshot_base_fields.chain,
                opendex::api::types::TokenSnapshotBaseChain::Sol
            )
        })
        .unwrap_or(&tokens[0]);
    let chain = target.token_snapshot_base_fields.chain.to_string();
    let address = target.token_snapshot_base_fields.token_address.clone();
    println!(
        "scanner {} candidates; watching {} {} at ${}",
        tokens.len().min(20),
        target.token_snapshot_base_fields.token_symbol,
        address,
        target
            .token_snapshot_base_fields
            .quote
            .token_market_valuation_fields
            .price_usd_str
    );
    Ok((chain, address))
}

fn run_realtime(
    sdk: &OpenDexSdk,
    token: String,
    ws_url: &str,
    chain: &str,
    address: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let transport = WebSocketTransport::connect(ws_url)?;
    let inbound = transport.inbound();
    let options = sdk
        .session_options(Box::new(transport))
        .with_token_provider(Arc::new(TokenStore(token)))
        .with_config(opendex::realtime::SessionConfig {
            max_queued_events: 5_000,
            max_frame_bytes: 8 * 1024 * 1024,
            max_json_depth: 64,
            ..Default::default()
        });
    let mut session = RealtimeSession::new(options)?;
    session.connect()?;

    let scanner = subscribe_scanner_tokens(
        &mut session,
        ScannerTokensSubscriptionParams {
            view: Some("new".into()),
            time_frame: Some("1H".into()),
            ..Default::default()
        },
    );
    let swaps = bootstrap_token_swaps(
        &mut session,
        TokenSwapsPathParams {
            chain: chain.to_string(),
            address: address.to_string(),
        },
        TokenSwapsFilterParams {
            side: Some("BUY".into()),
            min_usd: Some("100".into()),
            ..Default::default()
        },
        Default::default(),
    );
    pump_until(
        &mut session,
        &inbound,
        || scanner.inner().status() == SubscriptionStatus::Ready,
        "scanner",
    )?;
    pump_until(
        &mut session,
        &inbound,
        || swaps.inner().status() == SubscriptionStatus::Ready,
        "swaps",
    )?;

    let snapshot = swaps.inner().canonical_snapshot();
    println!(
        "subscribed scanner={:?} swaps={:?} snapshot={}",
        scanner.inner().status(),
        swaps.inner().status(),
        snapshot.as_array().map(|rows| rows.len()).unwrap_or(0)
    );

    let run_seconds = env::var("OPENDEX_RUN_SECONDS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(15);
    let deadline = Instant::now() + Duration::from_secs(run_seconds);
    while Instant::now() < deadline {
        if let Some(message) = inbound.recv_timeout(Duration::from_millis(100))? {
            match message {
                InboundMessage::Text(text) => session.receive_json(&text),
                InboundMessage::Closed { code, reason } => {
                    println!("socket closed {code} {reason}");
                    break;
                }
            }
        }
        session.advance_time(0);
        while let Some(event) = scanner.next_typed() {
            match event? {
                ScannerTokensTopicEvent::ScannerTokens(data) => {
                    println!("scanner SCANNER_TOKENS rows={}", data.tokens.len());
                }
                ScannerTokensTopicEvent::ScannerUpdate(data) => {
                    println!("scanner SCANNER_UPDATE rows={}", data.tokens.len());
                }
            }
        }
        while let Some(event) = swaps.next_typed() {
            match event? {
                TokenSwapsTopicEvent::TokenSwaps(rows) => {
                    println!("swaps TOKEN_SWAPS rows={}", rows.len());
                }
            }
        }
    }

    let diagnostics = session.diagnostics();
    println!(
        "realtime diagnostics reconnects={} dropped={} auth={:?}",
        diagnostics.reconnects, diagnostics.dropped_events, diagnostics.auth_state
    );
    session.close();
    Ok(())
}

fn pump_until(
    session: &mut RealtimeSession,
    inbound: &InboundReceiver,
    predicate: impl Fn() -> bool,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !predicate() {
        if Instant::now() > deadline {
            return Err(format!("{label} did not become ready").into());
        }
        if let Some(message) = inbound.recv_timeout(Duration::from_millis(100))? {
            match message {
                InboundMessage::Text(text) => session.receive_json(&text),
                InboundMessage::Closed { code, reason } => {
                    return Err(format!(
                        "socket closed while waiting for {label}: {code} {reason}"
                    )
                    .into());
                }
            }
        }
        session.advance_time(0);
    }
    Ok(())
}

async fn prepare_withdrawal(sdk: &OpenDexSdk) -> Result<(), Box<dyn std::error::Error>> {
    let destination = match env::var("OPENDEX_WITHDRAW_ADDRESS") {
        Ok(value) if !value.is_empty() => value,
        _ => {
            println!("withdrawal skipped (set OPENDEX_WITHDRAW_ADDRESS to prepare one)");
            return Ok(());
        }
    };
    let amount = env::var("OPENDEX_WITHDRAW_AMOUNT").unwrap_or_else(|_| "0.01".to_string());
    let chain = match env::var("OPENDEX_WITHDRAW_CHAIN").as_deref() {
        Ok("RH") => Chain::Rh,
        _ => Chain::Sol,
    };

    let prepared = sdk
        .prepare_wallet_withdrawal_exact(&ExactWalletWithdrawRequest::native(
            amount,
            chain,
            destination,
        ))
        .await?;
    println!(
        "prepared withdrawal model={:?} source={} payloadBytes={}",
        prepared.signature_model,
        prepared.source_address,
        prepared.transaction_to_sign.len()
    );
    if let Some(owner_proof) = &prepared.owner_proof {
        println!(
            "owner proof ({:?}): {}",
            owner_proof.kind, owner_proof.message
        );
    }

    let signature = env::var("OPENDEX_WITHDRAW_SIGNATURE").ok();
    if env::var("OPENDEX_CONFIRM_WITHDRAWAL").as_deref() != Ok("1") || signature.is_none() {
        println!(
            "withdrawal not broadcast; set OPENDEX_CONFIRM_WITHDRAWAL=1 and OPENDEX_WITHDRAW_SIGNATURE to confirm"
        );
        return Ok(());
    }
    let signature = signature.expect("checked above");
    let mut confirmation = WalletWithdrawConfirmRequest {
        transaction_to_sign: prepared.transaction_to_sign.clone(),
        ..Default::default()
    };
    if let Some(owner_proof) = &prepared.owner_proof {
        confirmation.preview_id = Some(owner_proof.preview_id.clone());
        confirmation.owner_proof = Some(WalletWithdrawOwnerProof {
            id_token: None,
            kind: WalletWithdrawOwnerProofKind::Wallet,
            signature: Some(signature),
            ts: owner_proof.ts,
        });
    } else {
        confirmation.signature = Some(signature);
    }
    let confirmed = sdk
        .rest
        .user_v2
        .confirm_wallet_withdrawal(&confirmation, None)
        .await?;
    println!(
        "withdrawal {:?} signature={}",
        confirmed.status, confirmed.signature
    );
    Ok(())
}
