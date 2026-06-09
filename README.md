# DrakulaTrade Rust Library

[![fern shield](https://img.shields.io/badge/%F0%9F%8C%BF-Built%20with%20Fern-brightgreen)](https://buildwithfern.com?utm_source=github&utm_medium=github&utm_campaign=readme&utm_source=DrakulaTrade%2FRust)
[![crates.io shield](https://img.shields.io/crates/v/drakula_trade_api)](https://crates.io/crates/drakula_trade_api)

The DrakulaTrade Rust library provides convenient access to the DrakulaTrade APIs from Rust.

## Table of Contents

- [Installation](#installation)
- [Reference](#reference)
- [Usage](#usage)
- [Errors](#errors)
- [Request Types](#request-types)
- [Advanced](#advanced)
  - [Retries](#retries)
  - [Timeouts](#timeouts)
  - [Additional Headers](#additional-headers)
  - [Additional Query String Parameters](#additional-query-string-parameters)
- [Contributing](#contributing)

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
drakula_trade_api = "0.1.0"
```

Or install via cargo:

```sh
cargo add drakula_trade_api
```

## Reference

A full reference for this library is available [here](./reference.md).

## Usage

Instantiate and use the client with the following:

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client
        .autobuy_v2
        .autobuy_create_bot(
            &CreateAutobuyBotRequest {
                auto_buy_type: V2TokenCallType::Algo,
                chain_configs: vec![CreateChainConfig {
                    amount: SwapAmountType::Native {
                        data: SwapAmountTypeNative {
                            amount: U256("1000000000000000000".to_string()),
                            ..Default::default()
                        },
                    },
                    chain: SupportedChainName::Eth,
                    priority_settings: PrioritySettings {
                        buy_gas_limit: None,
                        buy_gas_price: None,
                        buy_gas_price_type: GasPriceType::Low,
                        buy_slippage: None,
                        sell_gas_limit: None,
                        sell_gas_price: None,
                        sell_gas_price_type: GasPriceType::Low,
                        sell_slippage: None,
                        transaction_transport: TransactionTransport::Mempool,
                    },
                    wallet_address: Address(
                        "So11111111111111111111111111111111111111112".to_string(),
                    ),
                }],
                identifier: "identifier".to_string(),
                position: V2PositionRequest {
                    auto_slippage: None,
                    block_delay: None,
                    buy_at: None,
                    buy_gas_limit: None,
                    buy_gas_price: None,
                    buy_gas_price_type: GasPriceType::Low,
                    defender: None,
                    max_buy_fee: None,
                    max_sell_fee: None,
                    sell_gas_limit: None,
                    sell_gas_price: None,
                    sell_gas_price_type: GasPriceType::Low,
                    sell_targets: vec![V2SellTargetType::Multiple {
                        data: V2SellTargetTypeMultiple {
                            multiple: HumanMultiplier(2.0),
                            percentage: HumanPercent(10.0),
                            ..Default::default()
                        },
                    }],
                    slippage_buy: None,
                    slippage_sell: None,
                    stop_loss: None,
                    timeout: None,
                    transaction_transport: TransactionTransport::Mempool,
                },
            },
            None,
        )
        .await;
}
```

## Errors

When the API returns a non-success status code (4xx or 5xx response), an error will be returned.

```rust
match client.autobuy_v2.autobuy_create_bot(None)?.await {
    Ok(response) => {
        println!("Success: {:?}", response);
    },
    Err(ApiError::HTTP { status, message }) => {
        println!("API Error {}: {:?}", status, message);
    },
    Err(e) => {
        println!("Other error: {:?}", e);
    }
}
```

## Request Types

The SDK exports all request types as Rust structs. Simply import them from the crate to access them:

```rust
use drakula_trade_api::prelude::{*};

let request = UpdateWalletSelectedRequest {
    ...
};
```

## Advanced

### Retries

The SDK is instrumented with automatic retries with exponential backoff. A request will be retried as long
as the request is deemed retryable and the number of retry attempts has not grown larger than the configured
retry limit (default: 2).

A request is deemed retryable when any of the following HTTP status codes is returned:

- [408](https://developer.mozilla.org/en-US/docs/Web/HTTP/Status/408) (Timeout)
- [429](https://developer.mozilla.org/en-US/docs/Web/HTTP/Status/429) (Too Many Requests)
- [5XX](https://developer.mozilla.org/en-US/docs/Web/HTTP/Status#server_error_responses) (Internal Server Error)

The `retryStatusCodes` configuration controls which [5XX](https://developer.mozilla.org/en-US/docs/Web/HTTP/Status#server_error_responses) status codes are retried:

- `legacy` (default): Retries `408`, `429`, and all `>= 500`
- `recommended`: Retries `408`, `429`, `502`, `503`, `504` only (excludes `500 Internal Server Error` to avoid retrying non-idempotent failures)

Use the `max_retries` method to configure this behavior.

```rust
let response = client.autobuy_v2.autobuy_create_bot(
    Some(RequestOptions::new().max_retries(3))
)?.await;
```

### Timeouts

The SDK defaults to a 30 second timeout. Use the `timeout` method to configure this behavior.

```rust
let response = client.autobuy_v2.autobuy_create_bot(
    Some(RequestOptions::new().timeout_seconds(30))
)?.await;
```

### Additional Headers

You can add custom headers to requests using `RequestOptions`.

```rust
let response = client.autobuy_v2.autobuy_create_bot(
    Some(
        RequestOptions::new()
            .additional_header("X-Custom-Header", "custom-value")
            .additional_header("X-Another-Header", "another-value")
    )
)?
.await;
```

### Additional Query String Parameters

You can add custom query parameters to requests using `RequestOptions`.

```rust
let response = client.autobuy_v2.autobuy_create_bot(
    Some(
        RequestOptions::new()
            .additional_query_param("filter", "active")
            .additional_query_param("sort", "desc")
    )
)?
.await;
```

## Contributing

While we value open-source contributions to this SDK, this library is generated programmatically.
Additions made directly to this library would have to be moved over to our generation code,
otherwise they would be overwritten upon the next generated release. Feel free to open a PR as
a proof of concept, but know that we will not be able to merge it as-is. We suggest opening
an issue first to discuss with us!

On the other hand, contributions to the README are always very welcome!
