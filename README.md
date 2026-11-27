# opendex (Rust)

One crate with the Fern-generated REST client, the realtime WebSocket runtime, and
REST-backed snapshot bootstrap.

## Setup

```toml
[dependencies]
opendex = { path = "sdks/rust" }
```

## REST

```rust
use opendex::prelude::*;

let client = ApiClient::new(ClientConfig {
    token: Some(token),
    ..Default::default()
})?;
client.auth_v_2.auth_refresh(None).await?;
```

The generated REST client includes `auth_v2`, typed resources, and cursor pagination
helpers. For POST-body cursor endpoints the combined crate adds
`ScannerV2Client::scanner_tokens_all`, and `TokenV2Client` adds `token_calls_all`,
`token_holders_all`, and `token_swaps_all`.

## Combined facade

`opendex::sdk::OpenDexSdk::new(base_url, token, api_key)` builds the REST client and
snapshot source together. `session_options(transport)` returns standard realtime options
with REST snapshots already wired.

## Withdrawals

All referral, wallet, Hyperliquid, and Polymarket withdrawal methods are generated.
Use the exact-decimal helper for the legacy two-step wallet flow:

```rust
use opendex::api::types::Chain;
use opendex::withdrawals::ExactWalletWithdrawRequest;

let prepared = sdk
    .prepare_wallet_withdrawal_exact(&ExactWalletWithdrawRequest::native(
        "0.123456789012345678",
        Chain::Rh,
        address,
    ))
    .await?;
let confirmed = sdk
    .rest
    .user_v_2
    .confirm_wallet_withdrawal(
        &opendex::api::types::WalletWithdrawConfirmRequest {
            transaction_to_sign: prepared.transaction_to_sign,
            ..Default::default()
        },
        None,
    )
    .await?;
```

`managed_transfer` takes atomic units as a string. `referral_create_withdrawal` takes the
required idempotency key as its first argument. `scanner_tokens_pager` and
`token_swaps_pager` stream pages without accumulating the full feed. `sdk.with_token(...)`
rotates the JWT while preserving the rest of the client config.

## Realtime + REST snapshots

```rust
use opendex::realtime::{
    bootstrap_token_swaps, RealtimeSession, SessionOptions, SnapshotSubscribeOptions,
    TokenSwapsFilterParams, TokenSwapsPathParams,
};
use opendex::rest_snapshot::RestSnapshotSource;
use reqwest::blocking::Client;

let snapshots = RestSnapshotSource::new(
    base_url,
    Some(token),
    Some(api_key),
    vec![],
    Client::new(),
);
let options = SessionOptions::new(Box::new(transport))
    .with_standard_rules()
    .with_snapshot_provider(snapshots.snapshot_fetch());
let mut session = RealtimeSession::new(options)?;

let swaps = bootstrap_token_swaps(
    &mut session,
    TokenSwapsPathParams { chain: "SOL".into(), address },
    TokenSwapsFilterParams::default(),
    SnapshotSubscribeOptions::default(),
);
```

Realtime lives under `opendex::realtime`. The REST transport is used for snapshot
bootstrap, auth callbacks, and pagination. With `--features websocket`, the built-in
transport supports both `ws://` and `wss://` using rustls and bundled WebPKI roots.

## Test

```sh
cd sdks/rust
cargo test --features websocket
```
