# Reference
## Account v2
<details><summary><code>client.account_v2.<a href="/src/api/resources/account_v2/client.rs">account_get_wallets</a>() -> Result&lt;WalletsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.account_v2.account_get_wallets(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.account_v2.<a href="/src/api/resources/account_v2/client.rs">account_update_wallet_selected</a>(chain: SupportedChainName, address: Address, request: UpdateWalletSelectedRequest) -> Result&lt;(), ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .account_v2
        .account_update_wallet_selected(
            &SupportedChainName::Eth,
            &Address("So11111111111111111111111111111111111111112".to_string()),
            &UpdateWalletSelectedRequest { selected: true },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` — Chain
    
</dd>
</dl>

<dl>
<dd>

**address:** `Address` — Wallet address
    
</dd>
</dl>

<dl>
<dd>

**selected:** `bool` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## Autobuy v2
<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_list_bots</a>() -> Result&lt;Vec&lt;AutobuyBotResponse&gt;, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.autobuy_v2.autobuy_list_bots(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_create_bot</a>(request: CreateAutobuyBotRequest) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**auto_buy_type:** `V2TokenCallType` 
    
</dd>
</dl>

<dl>
<dd>

**chain_configs:** `Vec<CreateChainConfig>` 
    
</dd>
</dl>

<dl>
<dd>

**identifier:** `String` — Caller ID from /v2/callers/* endpoints matching the autoBuyType
    
</dd>
</dl>

<dl>
<dd>

**position:** `V2PositionRequest` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_get_bot</a>(bot_id: String) -> Result&lt;AutobuyBotResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .autobuy_get_bot(&"botId".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_delete_bot</a>(bot_id: String) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .autobuy_delete_bot(&"botId".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_update_chain_config</a>(bot_id: String, chain: SupportedChainName, request: PartialChainAutoBuyConfig) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .autobuy_update_chain_config(
            &"botId".to_string(),
            &SupportedChainName::Eth,
            &PartialChainAutoBuyConfig {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**priority_settings:** `Option<Option<PartialChainAutoBuyPrioritySettings>>` 
    
</dd>
</dl>

<dl>
<dd>

**swap_amount:** `Option<Option<SwapAmountType>>` 
    
</dd>
</dl>

<dl>
<dd>

**wallet_address:** `Option<Option<Address>>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_update_position</a>(bot_id: String, request: PartialPosition) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .autobuy_update_position(
            &"botId".to_string(),
            &PartialPosition {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_get_bot_stats</a>(bot_id: String) -> Result&lt;AutobuyBotDetailedStatsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .autobuy_get_bot_stats(&"botId".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_update_bot_status</a>(bot_id: String, request: UpdateAutobuyBotStatusRequest) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .autobuy_update_bot_status(
            &"botId".to_string(),
            &UpdateAutobuyBotStatusRequest { is_active: true },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**is_active:** `bool` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_update_stop_loss</a>(bot_id: String, request: UpdateStopLossRequest) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .autobuy_update_stop_loss(
            &"botId".to_string(),
            &UpdateStopLossRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_add_target</a>(bot_id: String, request: V2SellTargetType) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .autobuy_add_target(
            &"botId".to_string(),
            &V2SellTargetType::Multiple {
                data: V2SellTargetTypeMultiple {
                    multiple: HumanMultiplier(2.0),
                    percentage: HumanPercent(10.0),
                    ..Default::default()
                },
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_delete_target</a>(bot_id: String, target_id: String) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .autobuy_delete_target(&"botId".to_string(), &"targetId".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**target_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_update_target</a>(bot_id: String, target_id: String, request: V2SellTargetType) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .autobuy_update_target(
            &"botId".to_string(),
            &"targetId".to_string(),
            &V2SellTargetType::Multiple {
                data: V2SellTargetTypeMultiple {
                    multiple: HumanMultiplier(2.0),
                    percentage: HumanPercent(10.0),
                    ..Default::default()
                },
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**target_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_get_bot_active_trades</a>(bot_id: String, page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedTradeResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .autobuy_get_bot_active_trades(
            &"botId".to_string(),
            &AutobuyGetBotActiveTradesQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_get_bot_completed_trades</a>(bot_id: String, page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedTradeResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .autobuy_get_bot_completed_trades(
            &"botId".to_string(),
            &AutobuyGetBotCompletedTradesQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_get_stats</a>() -> Result&lt;BotStatsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.autobuy_v2.autobuy_get_stats(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_get_all_active_trades</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedTradeResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .autobuy_get_all_active_trades(
            &AutobuyGetAllActiveTradesQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.autobuy_v2.<a href="/src/api/resources/autobuy_v2/client.rs">autobuy_get_all_completed_trades</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedTradeResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .autobuy_get_all_completed_trades(
            &AutobuyGetAllCompletedTradesQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## Callers v2
<details><summary><code>client.callers_v2.<a href="/src/api/resources/callers_v2/client.rs">callers_list_builtin</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedBuiltinCallerResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .callers_v2
        .callers_list_builtin(
            &CallersListBuiltinQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.callers_v2.<a href="/src/api/resources/callers_v2/client.rs">callers_leaderboard</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;, filter: Option&lt;LeaderboardFilter&gt;, sort_by: Option&lt;Option&lt;LeaderboardSortBy&gt;&gt;, sort_desc: Option&lt;Option&lt;bool&gt;&gt;, timeframe: Option&lt;Option&lt;LeaderboardTimeframe&gt;&gt;, min_winrate: Option&lt;Option&lt;f64&gt;&gt;, max_winrate: Option&lt;Option&lt;f64&gt;&gt;, min_calls: Option&lt;Option&lt;i64&gt;&gt;, max_calls: Option&lt;Option&lt;i64&gt;&gt;, min_performance_score: Option&lt;Option&lt;i64&gt;&gt;, max_performance_score: Option&lt;Option&lt;i64&gt;&gt;, builtin_only: Option&lt;Option&lt;bool&gt;&gt;) -> Result&lt;PaginatedLeaderboardResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Returns a ranked list of callers with their trading performance stats (win rate, returns, top calls, win distribution).

Covers all caller types: built-in callers, user-connected Telegram chats, custom user lists, and copytrade wallets.

## Filters
- **`filter`** (required): `TOP` returns the best-performing callers globally. `NEW` returns recently added callers. `ACTIVE` returns callers that have an active autobuy/copytrade bot.
- **`sources`**: Restrict results to specific caller types. Omit to include all types.
- **`timeframe`**: Limit stats to calls made within this many days (1, 3, 7, or 30).
- **`builtinOnly`**: When `true`, returns only built-in callers. Authenticated users can use this to get the same global leaderboard that unauthenticated users see. When `false` or omitted, authenticated users see their own callers.

## Authentication
- All filters work without auth — unauthenticated requests always return built-in callers only.
- `NEW` and `ACTIVE` filters require authentication to see user-specific callers.
- Authenticated users can pass `builtinOnly=true` to any filter to get built-in callers instead of their own.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .callers_v2
        .callers_leaderboard(
            &CallersLeaderboardQueryRequest {
                filter: LeaderboardFilter::Top,
                page: None,
                limit: None,
                sources: vec![],
                sort_by: None,
                sort_desc: None,
                timeframe: None,
                min_winrate: None,
                max_winrate: None,
                min_calls: None,
                max_calls: None,
                min_performance_score: None,
                max_performance_score: None,
                builtin_only: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**filter:** `LeaderboardFilter` 
    
</dd>
</dl>

<dl>
<dd>

**sources:** `Option<CallerSource>` 
    
</dd>
</dl>

<dl>
<dd>

**sort_by:** `Option<LeaderboardSortBy>` 
    
</dd>
</dl>

<dl>
<dd>

**sort_desc:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**timeframe:** `Option<LeaderboardTimeframe>` 
    
</dd>
</dl>

<dl>
<dd>

**min_winrate:** `Option<f64>` 
    
</dd>
</dl>

<dl>
<dd>

**max_winrate:** `Option<f64>` 
    
</dd>
</dl>

<dl>
<dd>

**min_calls:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**max_calls:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**min_performance_score:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**max_performance_score:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**builtin_only:** `Option<bool>` 

When `true`, returns only built-in callers regardless of authentication (`builtinOnly` in the API).
This lets authenticated users access the same global leaderboard that unauthenticated users see.
When `false` or omitted, authenticated users see their own callers (Telegram connections, user lists, copytrade wallets, etc.).
Unauthenticated requests always return built-in callers regardless of this flag.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.callers_v2.<a href="/src/api/resources/callers_v2/client.rs">callers_list_senders</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedCallerSenderResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .callers_v2
        .callers_list_senders(
            &CallersListSendersQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.callers_v2.<a href="/src/api/resources/callers_v2/client.rs">callers_list_telegram_chats</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedTelegramChatCallerResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .callers_v2
        .callers_list_telegram_chats(
            &CallersListTelegramChatsQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.callers_v2.<a href="/src/api/resources/callers_v2/client.rs">callers_list_user_lists</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedUserListCallerResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .callers_v2
        .callers_list_user_lists(
            &CallersListUserListsQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.callers_v2.<a href="/src/api/resources/callers_v2/client.rs">callers_list_wallets</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedWalletCallerResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .callers_v2
        .callers_list_wallets(
            &CallersListWalletsQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## Copytrade v2
<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_list_bots</a>() -> Result&lt;Vec&lt;CopytradeBotResponse&gt;, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.copytrade_v2.copytrade_list_bots(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_create_bot</a>(request: CreateCopytradeBotRequest) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_create_bot(
            &CreateCopytradeBotRequest {
                amount: V2CopyTradeAmountType::Fixed {
                    data: V2CopyTradeAmountTypeFixed {
                        amount: SwapAmountType::Native {
                            data: SwapAmountTypeNative {
                                amount: U256("1000000000000000000".to_string()),
                                ..Default::default()
                            },
                        },
                    },
                },
                chain: SupportedChainName::Eth,
                copy_wallet_id: "copyWalletId".to_string(),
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
                wallet_address: Address("So11111111111111111111111111111111111111112".to_string()),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**amount:** `V2CopyTradeAmountType` 
    
</dd>
</dl>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**copy_wallet_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**position:** `V2PositionRequest` 
    
</dd>
</dl>

<dl>
<dd>

**wallet_address:** `Address` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_get_bot</a>(bot_id: String) -> Result&lt;CopytradeBotResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_get_bot(&"botId".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_delete_bot</a>(bot_id: String) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_delete_bot(&"botId".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_update_amount</a>(bot_id: String, request: UpdateCopyAmountRequest) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_update_amount(
            &"botId".to_string(),
            &UpdateCopyAmountRequest {
                amount: V2CopyTradeAmountType::Fixed {
                    data: V2CopyTradeAmountTypeFixed {
                        amount: SwapAmountType::Native {
                            data: SwapAmountTypeNative {
                                amount: U256("1000000000000000000".to_string()),
                                ..Default::default()
                            },
                        },
                    },
                },
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**amount:** `V2CopyTradeAmountType` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_update_position</a>(bot_id: String, request: PartialPosition) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_update_position(
            &"botId".to_string(),
            &PartialPosition {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_get_bot_stats</a>(bot_id: String) -> Result&lt;CopytradeBotDetailedStatsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_get_bot_stats(&"botId".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_update_bot_status</a>(bot_id: String, request: UpdateCopytradeBotStatusRequest) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_update_bot_status(
            &"botId".to_string(),
            &UpdateCopytradeBotStatusRequest { is_active: true },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**is_active:** `bool` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_update_stop_loss</a>(bot_id: String, request: UpdateStopLossRequest) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_update_stop_loss(
            &"botId".to_string(),
            &UpdateStopLossRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_add_target</a>(bot_id: String, request: V2SellTargetType) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_add_target(
            &"botId".to_string(),
            &V2SellTargetType::Multiple {
                data: V2SellTargetTypeMultiple {
                    multiple: HumanMultiplier(2.0),
                    percentage: HumanPercent(10.0),
                    ..Default::default()
                },
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_delete_target</a>(bot_id: String, target_id: String) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_delete_target(&"botId".to_string(), &"targetId".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**target_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_update_target</a>(bot_id: String, target_id: String, request: V2SellTargetType) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_update_target(
            &"botId".to_string(),
            &"targetId".to_string(),
            &V2SellTargetType::Multiple {
                data: V2SellTargetTypeMultiple {
                    multiple: HumanMultiplier(2.0),
                    percentage: HumanPercent(10.0),
                    ..Default::default()
                },
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**target_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_get_bot_active_trades</a>(bot_id: String, page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedTradeResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_get_bot_active_trades(
            &"botId".to_string(),
            &CopytradeGetBotActiveTradesQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_get_bot_completed_trades</a>(bot_id: String, page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedTradeResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_get_bot_completed_trades(
            &"botId".to_string(),
            &CopytradeGetBotCompletedTradesQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**bot_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_get_stats</a>() -> Result&lt;BotStatsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.copytrade_v2.copytrade_get_stats(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_get_all_active_trades</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedTradeResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_get_all_active_trades(
            &CopytradeGetAllActiveTradesQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_get_all_completed_trades</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedTradeResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_get_all_completed_trades(
            &CopytradeGetAllCompletedTradesQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_list_wallets</a>() -> Result&lt;Vec&lt;CopyWalletResponse&gt;, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.copytrade_v2.copytrade_list_wallets(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_add_wallet</a>(request: AddCopyWalletRequest) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_add_wallet(
            &AddCopyWalletRequest {
                address: Address("So11111111111111111111111111111111111111112".to_string()),
                chain: SupportedChainName::Eth,
                name: "name".to_string(),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**address:** `Address` 
    
</dd>
</dl>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**name:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_bulk_add_wallets</a>(request: BulkAddCopyWalletsRequest) -> Result&lt;BulkAddResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_bulk_add_wallets(
            &BulkAddCopyWalletsRequest {
                chain: SupportedChainName::Eth,
                wallets: vec![WalletEntry {
                    address: Address("So11111111111111111111111111111111111111112".to_string()),
                    name: "name".to_string(),
                    ..Default::default()
                }],
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**wallets:** `Vec<WalletEntry>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.copytrade_v2.<a href="/src/api/resources/copytrade_v2/client.rs">copytrade_remove_wallet</a>(wallet_id: String) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .copytrade_v2
        .copytrade_remove_wallet(&"walletId".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**wallet_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## Pages v2
<details><summary><code>client.pages_v2.<a href="/src/api/resources/pages_v2/client.rs">pages_autobots</a>() -> Result&lt;AutobotsPageResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Returns the user's autobuy and copytrade bots, aggregate stats per bot, source catalogs for bot creation (built-in callers, Telegram chats, user lists, tracked wallets), connected wallets, copy wallets, and the first page of active/completed positions across all bots of each type. All queries run concurrently. Requires authentication. Each field is nullable. Use `/v2/autobuy` and `/v2/copytrade` endpoints for bot management and position pagination.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.pages_v2.pages_autobots(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.pages_v2.<a href="/src/api/resources/pages_v2/client.rs">pages_memepool</a>() -> Result&lt;MemepoolPageResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Returns the first page of each bonding-curve phase (new, graduating, graduated) concurrently. Each field is nullable. Use `/v2/scanner/trenches?phase=...` for pagination within a specific phase.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.pages_v2.pages_memepool(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.pages_v2.<a href="/src/api/resources/pages_v2/client.rs">pages_scanner</a>() -> Result&lt;ScannerPageResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Returns the first page of each scanner tab (new, hot, volume, gainers) using default filters. All four queries execute concurrently. Each field is nullable — if one tab fails, the others still return. Use `/v2/scanner` endpoints for custom filters or pagination.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.pages_v2.pages_scanner(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.pages_v2.<a href="/src/api/resources/pages_v2/client.rs">pages_terminal</a>(chain: SupportedChainName, address: Address) -> Result&lt;TerminalPageResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Aggregates token info, stats, trades, traders, holders, candles, dev tokens, safety, and caller signals into a single response. Each field is nullable — individual sub-call failures do not fail the entire request. Designed for initial page load; use the dedicated `/v2/token` endpoints for subsequent pagination or filter changes.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .pages_v2
        .pages_terminal(
            &SupportedChainName::Eth,
            &Address("So11111111111111111111111111111111111111112".to_string()),
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` — Blockchain network (e.g. solana)
    
</dd>
</dl>

<dl>
<dd>

**address:** `Address` — Token contract address
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.pages_v2.<a href="/src/api/resources/pages_v2/client.rs">pages_trading</a>() -> Result&lt;TradingPageResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Returns the first page of active and completed trades, the user's trade config presets, the default trade config (if set), settings, and connected wallets. All queries run concurrently. Requires authentication. Each field is nullable. The `defaultTradeConfig` is the preset used as fallback when buying without explicit `configId` or `position`. Use `/v2/trade` endpoints for pagination or token-specific filtering.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.pages_v2.pages_trading(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.pages_v2.<a href="/src/api/resources/pages_v2/client.rs">pages_user</a>() -> Result&lt;UserPageResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Aggregates profile (stats, PnL, rank), wallets, favourites, trade config presets, settings, referral code, commission summary, fee rates for all chains (ETH, SOL, BASE, BSC), Telegram login status, and Telegram chats into a single response. Requires authentication. Each field is nullable — individual sub-call failures do not fail the entire request. Use the dedicated endpoints for pagination, mutations, or per-resource actions.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.pages_v2.pages_user(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.pages_v2.<a href="/src/api/resources/pages_v2/client.rs">pages_wallet</a>() -> Result&lt;WalletPageResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Returns the authenticated user's connected wallets with per-token balances, the aggregate total value across all wallets, referral commission withdraw destinations (current + legacy fee balances merged), and fee rates for all supported chains. All sub-queries run concurrently. Requires authentication.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.pages_v2.pages_wallet(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.pages_v2.<a href="/src/api/resources/pages_v2/client.rs">pages_wallet_connect</a>(request: WalletConnectRequest) -> Result&lt;WalletPageResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Authenticates via a Solana signed message by forwarding the request to the auth-backend (`POST /auth/login-sol-legacy` with `x-org-id` from the gateway). On success, returns the JWT `token` along with the same wallet page payload as `GET /v2/pages/wallet`: connected wallets with balances, aggregate `totalValueUsd`, referral commission `withdrawDestinations`, and per-chain fee rates. 

The `x-org-id` header is injected by the gateway based on the request domain — the frontend does not need to send it explicitly.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .pages_v2
        .pages_wallet_connect(
            &WalletConnectRequest {
                address: "address".to_string(),
                signature: "signature".to_string(),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**address:** `String` — Base58-encoded Solana public key.
    
</dd>
</dl>

<dl>
<dd>

**signature:** `String` — Base58-encoded detached signature of the challenge message.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.pages_v2.<a href="/src/api/resources/pages_v2/client.rs">pages_watchlist</a>() -> Result&lt;WatchlistPageResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Returns the watchlist feed for each tab (callers, copy-trade, telegram, user-list), the source catalogs for picker UIs (built-in callers, Telegram chats, user lists, tracked wallets), and the user's Telegram login status. All queries run concurrently. Each field is nullable. Unauthenticated requests receive only `callers` and `builtinCallers`. Use `/v2/watchlist` and `/v2/callers` endpoints for pagination or filtering.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.pages_v2.pages_watchlist(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## Referral v2
<details><summary><code>client.referral_v2.<a href="/src/api/resources/referral_v2/client.rs">referral_cashback</a>(request: WithdrawRequest) -> Result&lt;WithdrawResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .referral_v2
        .referral_cashback(
            &WithdrawRequest {
                address: Address("So11111111111111111111111111111111111111112".to_string()),
                chain: SupportedChainName::Eth,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.referral_v2.<a href="/src/api/resources/referral_v2/client.rs">referral_get_code</a>() -> Result&lt;ReferralCodeResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.referral_v2.referral_get_code(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.referral_v2.<a href="/src/api/resources/referral_v2/client.rs">referral_get_commissions</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedCommissionResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .referral_v2
        .referral_get_commissions(
            &ReferralGetCommissionsQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.referral_v2.<a href="/src/api/resources/referral_v2/client.rs">referral_get_commissions_summary</a>() -> Result&lt;CommissionSummaryResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .referral_v2
        .referral_get_commissions_summary(None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.referral_v2.<a href="/src/api/resources/referral_v2/client.rs">referral_get_fee_rate</a>(chain: Option&lt;SupportedChainName&gt;) -> Result&lt;FeeRateResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .referral_v2
        .referral_get_fee_rate(
            &ReferralGetFeeRateQueryRequest {
                chain: SupportedChainName::Eth,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.referral_v2.<a href="/src/api/resources/referral_v2/client.rs">referral_get_referrer</a>() -> Result&lt;ReferrerResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.referral_v2.referral_get_referrer(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.referral_v2.<a href="/src/api/resources/referral_v2/client.rs">referral_set_referrer</a>(request: SetReferrerRequest) -> Result&lt;(), ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .referral_v2
        .referral_set_referrer(
            &SetReferrerRequest {
                code: "code".to_string(),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**code:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.referral_v2.<a href="/src/api/resources/referral_v2/client.rs">referral_resolve_code</a>(code: Option&lt;String&gt;) -> Result&lt;ResolvedReferralResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .referral_v2
        .referral_resolve_code(
            &ReferralResolveCodeQueryRequest {
                code: "code".to_string(),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**code:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.referral_v2.<a href="/src/api/resources/referral_v2/client.rs">referral_withdraw</a>(request: WithdrawRequest) -> Result&lt;WithdrawResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .referral_v2
        .referral_withdraw(
            &WithdrawRequest {
                address: Address("So11111111111111111111111111111111111111112".to_string()),
                chain: SupportedChainName::Eth,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## Scanner v2
<details><summary><code>client.scanner_v2.<a href="/src/api/resources/scanner_v2/client.rs">scanner_list</a>(page: Option&lt;Option&lt;i64&gt;&gt;, rank_by: Option&lt;Option&lt;RankBy&gt;&gt;, order_by: Option&lt;Option&lt;OrderBy&gt;&gt;, time_frame: Option&lt;Option&lt;TimeFrame&gt;&gt;, chain: Option&lt;Option&lt;SupportedChainName&gt;&gt;, dex_paid: Option&lt;Option&lt;bool&gt;&gt;, freeze_authority_disabled: Option&lt;Option&lt;bool&gt;&gt;, mint_authority_disabled: Option&lt;Option&lt;bool&gt;&gt;, is_renounced: Option&lt;Option&lt;bool&gt;&gt;, is_verified: Option&lt;Option&lt;bool&gt;&gt;, lp_locked: Option&lt;Option&lt;bool&gt;&gt;, not_honeypot: Option&lt;Option&lt;bool&gt;&gt;, not_proxy: Option&lt;Option&lt;bool&gt;&gt;, hide_bonding_curve: Option&lt;Option&lt;bool&gt;&gt;, hide_bonding_curve_graduated: Option&lt;Option&lt;bool&gt;&gt;, max_dev_wallet_percent: Option&lt;Option&lt;String&gt;&gt;, max_wallet_percent: Option&lt;Option&lt;String&gt;&gt;, max_tx_percent: Option&lt;Option&lt;String&gt;&gt;, min_market_cap: Option&lt;Option&lt;String&gt;&gt;, max_market_cap: Option&lt;Option&lt;String&gt;&gt;, min_liquidity: Option&lt;Option&lt;String&gt;&gt;, max_liquidity: Option&lt;Option&lt;String&gt;&gt;, min_age_hours: Option&lt;Option&lt;String&gt;&gt;, max_age_hours: Option&lt;Option&lt;String&gt;&gt;, max_buy_tax: Option&lt;Option&lt;String&gt;&gt;, max_sell_tax: Option&lt;Option&lt;String&gt;&gt;, max_transfer_tax: Option&lt;Option&lt;String&gt;&gt;, min_buys5m: Option&lt;Option&lt;String&gt;&gt;, max_buys5m: Option&lt;Option&lt;String&gt;&gt;, min_buys1h: Option&lt;Option&lt;String&gt;&gt;, max_buys1h: Option&lt;Option&lt;String&gt;&gt;, min_buys6h: Option&lt;Option&lt;String&gt;&gt;, max_buys6h: Option&lt;Option&lt;String&gt;&gt;, min_buys24h: Option&lt;Option&lt;String&gt;&gt;, max_buys24h: Option&lt;Option&lt;String&gt;&gt;, min_sells5m: Option&lt;Option&lt;String&gt;&gt;, max_sells5m: Option&lt;Option&lt;String&gt;&gt;, min_sells1h: Option&lt;Option&lt;String&gt;&gt;, max_sells1h: Option&lt;Option&lt;String&gt;&gt;, min_sells6h: Option&lt;Option&lt;String&gt;&gt;, max_sells6h: Option&lt;Option&lt;String&gt;&gt;, min_sells24h: Option&lt;Option&lt;String&gt;&gt;, max_sells24h: Option&lt;Option&lt;String&gt;&gt;, min_txns5m: Option&lt;Option&lt;String&gt;&gt;, max_txns5m: Option&lt;Option&lt;String&gt;&gt;, min_txns1h: Option&lt;Option&lt;String&gt;&gt;, max_txns1h: Option&lt;Option&lt;String&gt;&gt;, min_txns6h: Option&lt;Option&lt;String&gt;&gt;, max_txns6h: Option&lt;Option&lt;String&gt;&gt;, min_txns24h: Option&lt;Option&lt;String&gt;&gt;, max_txns24h: Option&lt;Option&lt;String&gt;&gt;, min_volume5m: Option&lt;Option&lt;String&gt;&gt;, max_volume5m: Option&lt;Option&lt;String&gt;&gt;, min_volume1h: Option&lt;Option&lt;String&gt;&gt;, max_volume1h: Option&lt;Option&lt;String&gt;&gt;, min_volume6h: Option&lt;Option&lt;String&gt;&gt;, max_volume6h: Option&lt;Option&lt;String&gt;&gt;, min_volume24h: Option&lt;Option&lt;String&gt;&gt;, max_volume24h: Option&lt;Option&lt;String&gt;&gt;, min_price_change5m: Option&lt;Option&lt;String&gt;&gt;, max_price_change5m: Option&lt;Option&lt;String&gt;&gt;, min_price_change1h: Option&lt;Option&lt;String&gt;&gt;, max_price_change1h: Option&lt;Option&lt;String&gt;&gt;, min_price_change6h: Option&lt;Option&lt;String&gt;&gt;, max_price_change6h: Option&lt;Option&lt;String&gt;&gt;, min_price_change24h: Option&lt;Option&lt;String&gt;&gt;, max_price_change24h: Option&lt;Option&lt;String&gt;&gt;, has_website: Option&lt;Option&lt;bool&gt;&gt;, has_twitter: Option&lt;Option&lt;bool&gt;&gt;, has_telegram: Option&lt;Option&lt;bool&gt;&gt;, has_discord: Option&lt;Option&lt;bool&gt;&gt;, has_any_social: Option&lt;Option&lt;bool&gt;&gt;, min_snipers: Option&lt;Option&lt;String&gt;&gt;, max_snipers: Option&lt;Option&lt;String&gt;&gt;, min_bundlers: Option&lt;Option&lt;String&gt;&gt;, max_bundlers: Option&lt;Option&lt;String&gt;&gt;, min_insiders: Option&lt;Option&lt;String&gt;&gt;, max_insiders: Option&lt;Option&lt;String&gt;&gt;, min_traders: Option&lt;Option&lt;String&gt;&gt;, max_traders: Option&lt;Option&lt;String&gt;&gt;, min_sniper_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_sniper_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_bundler_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_bundler_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_insider_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_insider_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_trader_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_trader_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_dev_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_dev_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_top10holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_top10holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_call_count: Option&lt;Option&lt;String&gt;&gt;, max_call_count: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;ScannerResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .scanner_v2
        .scanner_list(
            &ScannerListQueryRequest {
                page: None,
                rank_by: None,
                order_by: None,
                time_frame: None,
                chain: None,
                platforms: vec![],
                dex_paid: None,
                freeze_authority_disabled: None,
                mint_authority_disabled: None,
                is_renounced: None,
                is_verified: None,
                lp_locked: None,
                not_honeypot: None,
                not_proxy: None,
                hide_bonding_curve: None,
                hide_bonding_curve_graduated: None,
                max_dev_wallet_percent: None,
                max_wallet_percent: None,
                max_tx_percent: None,
                min_market_cap: None,
                max_market_cap: None,
                min_liquidity: None,
                max_liquidity: None,
                min_age_hours: None,
                max_age_hours: None,
                max_buy_tax: None,
                max_sell_tax: None,
                max_transfer_tax: None,
                min_buys5m: None,
                max_buys5m: None,
                min_buys1h: None,
                max_buys1h: None,
                min_buys6h: None,
                max_buys6h: None,
                min_buys24h: None,
                max_buys24h: None,
                min_sells5m: None,
                max_sells5m: None,
                min_sells1h: None,
                max_sells1h: None,
                min_sells6h: None,
                max_sells6h: None,
                min_sells24h: None,
                max_sells24h: None,
                min_txns5m: None,
                max_txns5m: None,
                min_txns1h: None,
                max_txns1h: None,
                min_txns6h: None,
                max_txns6h: None,
                min_txns24h: None,
                max_txns24h: None,
                min_volume5m: None,
                max_volume5m: None,
                min_volume1h: None,
                max_volume1h: None,
                min_volume6h: None,
                max_volume6h: None,
                min_volume24h: None,
                max_volume24h: None,
                min_price_change5m: None,
                max_price_change5m: None,
                min_price_change1h: None,
                max_price_change1h: None,
                min_price_change6h: None,
                max_price_change6h: None,
                min_price_change24h: None,
                max_price_change24h: None,
                has_website: None,
                has_twitter: None,
                has_telegram: None,
                has_discord: None,
                has_any_social: None,
                min_snipers: None,
                max_snipers: None,
                min_bundlers: None,
                max_bundlers: None,
                min_insiders: None,
                max_insiders: None,
                min_traders: None,
                max_traders: None,
                min_sniper_holding_pct: None,
                max_sniper_holding_pct: None,
                min_bundler_holding_pct: None,
                max_bundler_holding_pct: None,
                min_insider_holding_pct: None,
                max_insider_holding_pct: None,
                min_trader_holding_pct: None,
                max_trader_holding_pct: None,
                min_dev_holding_pct: None,
                max_dev_holding_pct: None,
                min_top10holding_pct: None,
                max_top10holding_pct: None,
                callers: vec![],
                algos: vec![],
                telegram_connections: vec![],
                telegram_senders: vec![],
                wallets: vec![],
                min_call_count: None,
                max_call_count: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**rank_by:** `Option<RankBy>` 
    
</dd>
</dl>

<dl>
<dd>

**order_by:** `Option<OrderBy>` 
    
</dd>
</dl>

<dl>
<dd>

**time_frame:** `Option<TimeFrame>` 
    
</dd>
</dl>

<dl>
<dd>

**chain:** `Option<SupportedChainName>` 
    
</dd>
</dl>

<dl>
<dd>

**platforms:** `Option<DexFilter>` 
    
</dd>
</dl>

<dl>
<dd>

**dex_paid:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**freeze_authority_disabled:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**mint_authority_disabled:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**is_renounced:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**is_verified:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**lp_locked:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**not_honeypot:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**not_proxy:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**hide_bonding_curve:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**hide_bonding_curve_graduated:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**max_dev_wallet_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_wallet_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_tx_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_market_cap:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_market_cap:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_liquidity:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_liquidity:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_age_hours:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_age_hours:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buy_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sell_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_transfer_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**has_website:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_twitter:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_telegram:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_discord:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_any_social:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**min_snipers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_snipers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_bundlers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_bundlers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_insiders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_insiders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_traders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_traders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sniper_holding_pct:** `Option<String>` — Minimum percentage of total supply held by snipers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_sniper_holding_pct:** `Option<String>` — Maximum percentage of total supply held by snipers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_bundler_holding_pct:** `Option<String>` — Minimum percentage of total supply held by bundlers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_bundler_holding_pct:** `Option<String>` — Maximum percentage of total supply held by bundlers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_insider_holding_pct:** `Option<String>` — Minimum percentage of total supply held by insiders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_insider_holding_pct:** `Option<String>` — Maximum percentage of total supply held by insiders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_trader_holding_pct:** `Option<String>` — Minimum percentage of total supply held by traders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_trader_holding_pct:** `Option<String>` — Maximum percentage of total supply held by traders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_dev_holding_pct:** `Option<String>` — Minimum percentage of total supply held by the dev wallet (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_dev_holding_pct:** `Option<String>` — Maximum percentage of total supply held by the dev wallet (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_top10holding_pct:** `Option<String>` — Minimum percentage of total supply held by top 10 wallets (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_top10holding_pct:** `Option<String>` — Maximum percentage of total supply held by top 10 wallets (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**callers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**algos:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**telegram_connections:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**telegram_senders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**wallets:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_call_count:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_call_count:** `Option<String>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.scanner_v2.<a href="/src/api/resources/scanner_v2/client.rs">scanner_gainers</a>(page: Option&lt;Option&lt;i64&gt;&gt;, rank_by: Option&lt;Option&lt;RankBy&gt;&gt;, order_by: Option&lt;Option&lt;OrderBy&gt;&gt;, time_frame: Option&lt;Option&lt;TimeFrame&gt;&gt;, chain: Option&lt;Option&lt;SupportedChainName&gt;&gt;, dex_paid: Option&lt;Option&lt;bool&gt;&gt;, freeze_authority_disabled: Option&lt;Option&lt;bool&gt;&gt;, mint_authority_disabled: Option&lt;Option&lt;bool&gt;&gt;, is_renounced: Option&lt;Option&lt;bool&gt;&gt;, is_verified: Option&lt;Option&lt;bool&gt;&gt;, lp_locked: Option&lt;Option&lt;bool&gt;&gt;, not_honeypot: Option&lt;Option&lt;bool&gt;&gt;, not_proxy: Option&lt;Option&lt;bool&gt;&gt;, hide_bonding_curve: Option&lt;Option&lt;bool&gt;&gt;, hide_bonding_curve_graduated: Option&lt;Option&lt;bool&gt;&gt;, max_dev_wallet_percent: Option&lt;Option&lt;String&gt;&gt;, max_wallet_percent: Option&lt;Option&lt;String&gt;&gt;, max_tx_percent: Option&lt;Option&lt;String&gt;&gt;, min_market_cap: Option&lt;Option&lt;String&gt;&gt;, max_market_cap: Option&lt;Option&lt;String&gt;&gt;, min_liquidity: Option&lt;Option&lt;String&gt;&gt;, max_liquidity: Option&lt;Option&lt;String&gt;&gt;, min_age_hours: Option&lt;Option&lt;String&gt;&gt;, max_age_hours: Option&lt;Option&lt;String&gt;&gt;, max_buy_tax: Option&lt;Option&lt;String&gt;&gt;, max_sell_tax: Option&lt;Option&lt;String&gt;&gt;, max_transfer_tax: Option&lt;Option&lt;String&gt;&gt;, min_buys5m: Option&lt;Option&lt;String&gt;&gt;, max_buys5m: Option&lt;Option&lt;String&gt;&gt;, min_buys1h: Option&lt;Option&lt;String&gt;&gt;, max_buys1h: Option&lt;Option&lt;String&gt;&gt;, min_buys6h: Option&lt;Option&lt;String&gt;&gt;, max_buys6h: Option&lt;Option&lt;String&gt;&gt;, min_buys24h: Option&lt;Option&lt;String&gt;&gt;, max_buys24h: Option&lt;Option&lt;String&gt;&gt;, min_sells5m: Option&lt;Option&lt;String&gt;&gt;, max_sells5m: Option&lt;Option&lt;String&gt;&gt;, min_sells1h: Option&lt;Option&lt;String&gt;&gt;, max_sells1h: Option&lt;Option&lt;String&gt;&gt;, min_sells6h: Option&lt;Option&lt;String&gt;&gt;, max_sells6h: Option&lt;Option&lt;String&gt;&gt;, min_sells24h: Option&lt;Option&lt;String&gt;&gt;, max_sells24h: Option&lt;Option&lt;String&gt;&gt;, min_txns5m: Option&lt;Option&lt;String&gt;&gt;, max_txns5m: Option&lt;Option&lt;String&gt;&gt;, min_txns1h: Option&lt;Option&lt;String&gt;&gt;, max_txns1h: Option&lt;Option&lt;String&gt;&gt;, min_txns6h: Option&lt;Option&lt;String&gt;&gt;, max_txns6h: Option&lt;Option&lt;String&gt;&gt;, min_txns24h: Option&lt;Option&lt;String&gt;&gt;, max_txns24h: Option&lt;Option&lt;String&gt;&gt;, min_volume5m: Option&lt;Option&lt;String&gt;&gt;, max_volume5m: Option&lt;Option&lt;String&gt;&gt;, min_volume1h: Option&lt;Option&lt;String&gt;&gt;, max_volume1h: Option&lt;Option&lt;String&gt;&gt;, min_volume6h: Option&lt;Option&lt;String&gt;&gt;, max_volume6h: Option&lt;Option&lt;String&gt;&gt;, min_volume24h: Option&lt;Option&lt;String&gt;&gt;, max_volume24h: Option&lt;Option&lt;String&gt;&gt;, min_price_change5m: Option&lt;Option&lt;String&gt;&gt;, max_price_change5m: Option&lt;Option&lt;String&gt;&gt;, min_price_change1h: Option&lt;Option&lt;String&gt;&gt;, max_price_change1h: Option&lt;Option&lt;String&gt;&gt;, min_price_change6h: Option&lt;Option&lt;String&gt;&gt;, max_price_change6h: Option&lt;Option&lt;String&gt;&gt;, min_price_change24h: Option&lt;Option&lt;String&gt;&gt;, max_price_change24h: Option&lt;Option&lt;String&gt;&gt;, has_website: Option&lt;Option&lt;bool&gt;&gt;, has_twitter: Option&lt;Option&lt;bool&gt;&gt;, has_telegram: Option&lt;Option&lt;bool&gt;&gt;, has_discord: Option&lt;Option&lt;bool&gt;&gt;, has_any_social: Option&lt;Option&lt;bool&gt;&gt;, min_snipers: Option&lt;Option&lt;String&gt;&gt;, max_snipers: Option&lt;Option&lt;String&gt;&gt;, min_bundlers: Option&lt;Option&lt;String&gt;&gt;, max_bundlers: Option&lt;Option&lt;String&gt;&gt;, min_insiders: Option&lt;Option&lt;String&gt;&gt;, max_insiders: Option&lt;Option&lt;String&gt;&gt;, min_traders: Option&lt;Option&lt;String&gt;&gt;, max_traders: Option&lt;Option&lt;String&gt;&gt;, min_sniper_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_sniper_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_bundler_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_bundler_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_insider_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_insider_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_trader_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_trader_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_dev_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_dev_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_top10holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_top10holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_call_count: Option&lt;Option&lt;String&gt;&gt;, max_call_count: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;ScannerResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .scanner_v2
        .scanner_gainers(
            &ScannerGainersQueryRequest {
                page: None,
                rank_by: None,
                order_by: None,
                time_frame: None,
                chain: None,
                platforms: vec![],
                dex_paid: None,
                freeze_authority_disabled: None,
                mint_authority_disabled: None,
                is_renounced: None,
                is_verified: None,
                lp_locked: None,
                not_honeypot: None,
                not_proxy: None,
                hide_bonding_curve: None,
                hide_bonding_curve_graduated: None,
                max_dev_wallet_percent: None,
                max_wallet_percent: None,
                max_tx_percent: None,
                min_market_cap: None,
                max_market_cap: None,
                min_liquidity: None,
                max_liquidity: None,
                min_age_hours: None,
                max_age_hours: None,
                max_buy_tax: None,
                max_sell_tax: None,
                max_transfer_tax: None,
                min_buys5m: None,
                max_buys5m: None,
                min_buys1h: None,
                max_buys1h: None,
                min_buys6h: None,
                max_buys6h: None,
                min_buys24h: None,
                max_buys24h: None,
                min_sells5m: None,
                max_sells5m: None,
                min_sells1h: None,
                max_sells1h: None,
                min_sells6h: None,
                max_sells6h: None,
                min_sells24h: None,
                max_sells24h: None,
                min_txns5m: None,
                max_txns5m: None,
                min_txns1h: None,
                max_txns1h: None,
                min_txns6h: None,
                max_txns6h: None,
                min_txns24h: None,
                max_txns24h: None,
                min_volume5m: None,
                max_volume5m: None,
                min_volume1h: None,
                max_volume1h: None,
                min_volume6h: None,
                max_volume6h: None,
                min_volume24h: None,
                max_volume24h: None,
                min_price_change5m: None,
                max_price_change5m: None,
                min_price_change1h: None,
                max_price_change1h: None,
                min_price_change6h: None,
                max_price_change6h: None,
                min_price_change24h: None,
                max_price_change24h: None,
                has_website: None,
                has_twitter: None,
                has_telegram: None,
                has_discord: None,
                has_any_social: None,
                min_snipers: None,
                max_snipers: None,
                min_bundlers: None,
                max_bundlers: None,
                min_insiders: None,
                max_insiders: None,
                min_traders: None,
                max_traders: None,
                min_sniper_holding_pct: None,
                max_sniper_holding_pct: None,
                min_bundler_holding_pct: None,
                max_bundler_holding_pct: None,
                min_insider_holding_pct: None,
                max_insider_holding_pct: None,
                min_trader_holding_pct: None,
                max_trader_holding_pct: None,
                min_dev_holding_pct: None,
                max_dev_holding_pct: None,
                min_top10holding_pct: None,
                max_top10holding_pct: None,
                callers: vec![],
                algos: vec![],
                telegram_connections: vec![],
                telegram_senders: vec![],
                wallets: vec![],
                min_call_count: None,
                max_call_count: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**rank_by:** `Option<RankBy>` 
    
</dd>
</dl>

<dl>
<dd>

**order_by:** `Option<OrderBy>` 
    
</dd>
</dl>

<dl>
<dd>

**time_frame:** `Option<TimeFrame>` 
    
</dd>
</dl>

<dl>
<dd>

**chain:** `Option<SupportedChainName>` 
    
</dd>
</dl>

<dl>
<dd>

**platforms:** `Option<DexFilter>` 
    
</dd>
</dl>

<dl>
<dd>

**dex_paid:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**freeze_authority_disabled:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**mint_authority_disabled:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**is_renounced:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**is_verified:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**lp_locked:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**not_honeypot:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**not_proxy:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**hide_bonding_curve:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**hide_bonding_curve_graduated:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**max_dev_wallet_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_wallet_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_tx_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_market_cap:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_market_cap:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_liquidity:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_liquidity:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_age_hours:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_age_hours:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buy_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sell_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_transfer_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**has_website:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_twitter:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_telegram:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_discord:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_any_social:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**min_snipers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_snipers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_bundlers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_bundlers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_insiders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_insiders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_traders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_traders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sniper_holding_pct:** `Option<String>` — Minimum percentage of total supply held by snipers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_sniper_holding_pct:** `Option<String>` — Maximum percentage of total supply held by snipers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_bundler_holding_pct:** `Option<String>` — Minimum percentage of total supply held by bundlers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_bundler_holding_pct:** `Option<String>` — Maximum percentage of total supply held by bundlers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_insider_holding_pct:** `Option<String>` — Minimum percentage of total supply held by insiders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_insider_holding_pct:** `Option<String>` — Maximum percentage of total supply held by insiders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_trader_holding_pct:** `Option<String>` — Minimum percentage of total supply held by traders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_trader_holding_pct:** `Option<String>` — Maximum percentage of total supply held by traders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_dev_holding_pct:** `Option<String>` — Minimum percentage of total supply held by the dev wallet (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_dev_holding_pct:** `Option<String>` — Maximum percentage of total supply held by the dev wallet (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_top10holding_pct:** `Option<String>` — Minimum percentage of total supply held by top 10 wallets (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_top10holding_pct:** `Option<String>` — Maximum percentage of total supply held by top 10 wallets (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**callers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**algos:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**telegram_connections:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**telegram_senders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**wallets:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_call_count:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_call_count:** `Option<String>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.scanner_v2.<a href="/src/api/resources/scanner_v2/client.rs">scanner_hot</a>(page: Option&lt;Option&lt;i64&gt;&gt;, rank_by: Option&lt;Option&lt;RankBy&gt;&gt;, order_by: Option&lt;Option&lt;OrderBy&gt;&gt;, time_frame: Option&lt;Option&lt;TimeFrame&gt;&gt;, chain: Option&lt;Option&lt;SupportedChainName&gt;&gt;, dex_paid: Option&lt;Option&lt;bool&gt;&gt;, freeze_authority_disabled: Option&lt;Option&lt;bool&gt;&gt;, mint_authority_disabled: Option&lt;Option&lt;bool&gt;&gt;, is_renounced: Option&lt;Option&lt;bool&gt;&gt;, is_verified: Option&lt;Option&lt;bool&gt;&gt;, lp_locked: Option&lt;Option&lt;bool&gt;&gt;, not_honeypot: Option&lt;Option&lt;bool&gt;&gt;, not_proxy: Option&lt;Option&lt;bool&gt;&gt;, hide_bonding_curve: Option&lt;Option&lt;bool&gt;&gt;, hide_bonding_curve_graduated: Option&lt;Option&lt;bool&gt;&gt;, max_dev_wallet_percent: Option&lt;Option&lt;String&gt;&gt;, max_wallet_percent: Option&lt;Option&lt;String&gt;&gt;, max_tx_percent: Option&lt;Option&lt;String&gt;&gt;, min_market_cap: Option&lt;Option&lt;String&gt;&gt;, max_market_cap: Option&lt;Option&lt;String&gt;&gt;, min_liquidity: Option&lt;Option&lt;String&gt;&gt;, max_liquidity: Option&lt;Option&lt;String&gt;&gt;, min_age_hours: Option&lt;Option&lt;String&gt;&gt;, max_age_hours: Option&lt;Option&lt;String&gt;&gt;, max_buy_tax: Option&lt;Option&lt;String&gt;&gt;, max_sell_tax: Option&lt;Option&lt;String&gt;&gt;, max_transfer_tax: Option&lt;Option&lt;String&gt;&gt;, min_buys5m: Option&lt;Option&lt;String&gt;&gt;, max_buys5m: Option&lt;Option&lt;String&gt;&gt;, min_buys1h: Option&lt;Option&lt;String&gt;&gt;, max_buys1h: Option&lt;Option&lt;String&gt;&gt;, min_buys6h: Option&lt;Option&lt;String&gt;&gt;, max_buys6h: Option&lt;Option&lt;String&gt;&gt;, min_buys24h: Option&lt;Option&lt;String&gt;&gt;, max_buys24h: Option&lt;Option&lt;String&gt;&gt;, min_sells5m: Option&lt;Option&lt;String&gt;&gt;, max_sells5m: Option&lt;Option&lt;String&gt;&gt;, min_sells1h: Option&lt;Option&lt;String&gt;&gt;, max_sells1h: Option&lt;Option&lt;String&gt;&gt;, min_sells6h: Option&lt;Option&lt;String&gt;&gt;, max_sells6h: Option&lt;Option&lt;String&gt;&gt;, min_sells24h: Option&lt;Option&lt;String&gt;&gt;, max_sells24h: Option&lt;Option&lt;String&gt;&gt;, min_txns5m: Option&lt;Option&lt;String&gt;&gt;, max_txns5m: Option&lt;Option&lt;String&gt;&gt;, min_txns1h: Option&lt;Option&lt;String&gt;&gt;, max_txns1h: Option&lt;Option&lt;String&gt;&gt;, min_txns6h: Option&lt;Option&lt;String&gt;&gt;, max_txns6h: Option&lt;Option&lt;String&gt;&gt;, min_txns24h: Option&lt;Option&lt;String&gt;&gt;, max_txns24h: Option&lt;Option&lt;String&gt;&gt;, min_volume5m: Option&lt;Option&lt;String&gt;&gt;, max_volume5m: Option&lt;Option&lt;String&gt;&gt;, min_volume1h: Option&lt;Option&lt;String&gt;&gt;, max_volume1h: Option&lt;Option&lt;String&gt;&gt;, min_volume6h: Option&lt;Option&lt;String&gt;&gt;, max_volume6h: Option&lt;Option&lt;String&gt;&gt;, min_volume24h: Option&lt;Option&lt;String&gt;&gt;, max_volume24h: Option&lt;Option&lt;String&gt;&gt;, min_price_change5m: Option&lt;Option&lt;String&gt;&gt;, max_price_change5m: Option&lt;Option&lt;String&gt;&gt;, min_price_change1h: Option&lt;Option&lt;String&gt;&gt;, max_price_change1h: Option&lt;Option&lt;String&gt;&gt;, min_price_change6h: Option&lt;Option&lt;String&gt;&gt;, max_price_change6h: Option&lt;Option&lt;String&gt;&gt;, min_price_change24h: Option&lt;Option&lt;String&gt;&gt;, max_price_change24h: Option&lt;Option&lt;String&gt;&gt;, has_website: Option&lt;Option&lt;bool&gt;&gt;, has_twitter: Option&lt;Option&lt;bool&gt;&gt;, has_telegram: Option&lt;Option&lt;bool&gt;&gt;, has_discord: Option&lt;Option&lt;bool&gt;&gt;, has_any_social: Option&lt;Option&lt;bool&gt;&gt;, min_snipers: Option&lt;Option&lt;String&gt;&gt;, max_snipers: Option&lt;Option&lt;String&gt;&gt;, min_bundlers: Option&lt;Option&lt;String&gt;&gt;, max_bundlers: Option&lt;Option&lt;String&gt;&gt;, min_insiders: Option&lt;Option&lt;String&gt;&gt;, max_insiders: Option&lt;Option&lt;String&gt;&gt;, min_traders: Option&lt;Option&lt;String&gt;&gt;, max_traders: Option&lt;Option&lt;String&gt;&gt;, min_sniper_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_sniper_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_bundler_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_bundler_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_insider_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_insider_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_trader_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_trader_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_dev_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_dev_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_top10holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_top10holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_call_count: Option&lt;Option&lt;String&gt;&gt;, max_call_count: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;ScannerResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .scanner_v2
        .scanner_hot(
            &ScannerHotQueryRequest {
                page: None,
                rank_by: None,
                order_by: None,
                time_frame: None,
                chain: None,
                platforms: vec![],
                dex_paid: None,
                freeze_authority_disabled: None,
                mint_authority_disabled: None,
                is_renounced: None,
                is_verified: None,
                lp_locked: None,
                not_honeypot: None,
                not_proxy: None,
                hide_bonding_curve: None,
                hide_bonding_curve_graduated: None,
                max_dev_wallet_percent: None,
                max_wallet_percent: None,
                max_tx_percent: None,
                min_market_cap: None,
                max_market_cap: None,
                min_liquidity: None,
                max_liquidity: None,
                min_age_hours: None,
                max_age_hours: None,
                max_buy_tax: None,
                max_sell_tax: None,
                max_transfer_tax: None,
                min_buys5m: None,
                max_buys5m: None,
                min_buys1h: None,
                max_buys1h: None,
                min_buys6h: None,
                max_buys6h: None,
                min_buys24h: None,
                max_buys24h: None,
                min_sells5m: None,
                max_sells5m: None,
                min_sells1h: None,
                max_sells1h: None,
                min_sells6h: None,
                max_sells6h: None,
                min_sells24h: None,
                max_sells24h: None,
                min_txns5m: None,
                max_txns5m: None,
                min_txns1h: None,
                max_txns1h: None,
                min_txns6h: None,
                max_txns6h: None,
                min_txns24h: None,
                max_txns24h: None,
                min_volume5m: None,
                max_volume5m: None,
                min_volume1h: None,
                max_volume1h: None,
                min_volume6h: None,
                max_volume6h: None,
                min_volume24h: None,
                max_volume24h: None,
                min_price_change5m: None,
                max_price_change5m: None,
                min_price_change1h: None,
                max_price_change1h: None,
                min_price_change6h: None,
                max_price_change6h: None,
                min_price_change24h: None,
                max_price_change24h: None,
                has_website: None,
                has_twitter: None,
                has_telegram: None,
                has_discord: None,
                has_any_social: None,
                min_snipers: None,
                max_snipers: None,
                min_bundlers: None,
                max_bundlers: None,
                min_insiders: None,
                max_insiders: None,
                min_traders: None,
                max_traders: None,
                min_sniper_holding_pct: None,
                max_sniper_holding_pct: None,
                min_bundler_holding_pct: None,
                max_bundler_holding_pct: None,
                min_insider_holding_pct: None,
                max_insider_holding_pct: None,
                min_trader_holding_pct: None,
                max_trader_holding_pct: None,
                min_dev_holding_pct: None,
                max_dev_holding_pct: None,
                min_top10holding_pct: None,
                max_top10holding_pct: None,
                callers: vec![],
                algos: vec![],
                telegram_connections: vec![],
                telegram_senders: vec![],
                wallets: vec![],
                min_call_count: None,
                max_call_count: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**rank_by:** `Option<RankBy>` 
    
</dd>
</dl>

<dl>
<dd>

**order_by:** `Option<OrderBy>` 
    
</dd>
</dl>

<dl>
<dd>

**time_frame:** `Option<TimeFrame>` 
    
</dd>
</dl>

<dl>
<dd>

**chain:** `Option<SupportedChainName>` 
    
</dd>
</dl>

<dl>
<dd>

**platforms:** `Option<DexFilter>` 
    
</dd>
</dl>

<dl>
<dd>

**dex_paid:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**freeze_authority_disabled:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**mint_authority_disabled:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**is_renounced:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**is_verified:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**lp_locked:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**not_honeypot:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**not_proxy:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**hide_bonding_curve:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**hide_bonding_curve_graduated:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**max_dev_wallet_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_wallet_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_tx_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_market_cap:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_market_cap:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_liquidity:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_liquidity:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_age_hours:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_age_hours:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buy_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sell_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_transfer_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**has_website:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_twitter:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_telegram:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_discord:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_any_social:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**min_snipers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_snipers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_bundlers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_bundlers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_insiders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_insiders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_traders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_traders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sniper_holding_pct:** `Option<String>` — Minimum percentage of total supply held by snipers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_sniper_holding_pct:** `Option<String>` — Maximum percentage of total supply held by snipers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_bundler_holding_pct:** `Option<String>` — Minimum percentage of total supply held by bundlers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_bundler_holding_pct:** `Option<String>` — Maximum percentage of total supply held by bundlers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_insider_holding_pct:** `Option<String>` — Minimum percentage of total supply held by insiders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_insider_holding_pct:** `Option<String>` — Maximum percentage of total supply held by insiders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_trader_holding_pct:** `Option<String>` — Minimum percentage of total supply held by traders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_trader_holding_pct:** `Option<String>` — Maximum percentage of total supply held by traders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_dev_holding_pct:** `Option<String>` — Minimum percentage of total supply held by the dev wallet (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_dev_holding_pct:** `Option<String>` — Maximum percentage of total supply held by the dev wallet (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_top10holding_pct:** `Option<String>` — Minimum percentage of total supply held by top 10 wallets (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_top10holding_pct:** `Option<String>` — Maximum percentage of total supply held by top 10 wallets (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**callers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**algos:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**telegram_connections:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**telegram_senders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**wallets:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_call_count:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_call_count:** `Option<String>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.scanner_v2.<a href="/src/api/resources/scanner_v2/client.rs">scanner_new</a>(page: Option&lt;Option&lt;i64&gt;&gt;, rank_by: Option&lt;Option&lt;RankBy&gt;&gt;, order_by: Option&lt;Option&lt;OrderBy&gt;&gt;, time_frame: Option&lt;Option&lt;TimeFrame&gt;&gt;, chain: Option&lt;Option&lt;SupportedChainName&gt;&gt;, dex_paid: Option&lt;Option&lt;bool&gt;&gt;, freeze_authority_disabled: Option&lt;Option&lt;bool&gt;&gt;, mint_authority_disabled: Option&lt;Option&lt;bool&gt;&gt;, is_renounced: Option&lt;Option&lt;bool&gt;&gt;, is_verified: Option&lt;Option&lt;bool&gt;&gt;, lp_locked: Option&lt;Option&lt;bool&gt;&gt;, not_honeypot: Option&lt;Option&lt;bool&gt;&gt;, not_proxy: Option&lt;Option&lt;bool&gt;&gt;, hide_bonding_curve: Option&lt;Option&lt;bool&gt;&gt;, hide_bonding_curve_graduated: Option&lt;Option&lt;bool&gt;&gt;, max_dev_wallet_percent: Option&lt;Option&lt;String&gt;&gt;, max_wallet_percent: Option&lt;Option&lt;String&gt;&gt;, max_tx_percent: Option&lt;Option&lt;String&gt;&gt;, min_market_cap: Option&lt;Option&lt;String&gt;&gt;, max_market_cap: Option&lt;Option&lt;String&gt;&gt;, min_liquidity: Option&lt;Option&lt;String&gt;&gt;, max_liquidity: Option&lt;Option&lt;String&gt;&gt;, min_age_hours: Option&lt;Option&lt;String&gt;&gt;, max_age_hours: Option&lt;Option&lt;String&gt;&gt;, max_buy_tax: Option&lt;Option&lt;String&gt;&gt;, max_sell_tax: Option&lt;Option&lt;String&gt;&gt;, max_transfer_tax: Option&lt;Option&lt;String&gt;&gt;, min_buys5m: Option&lt;Option&lt;String&gt;&gt;, max_buys5m: Option&lt;Option&lt;String&gt;&gt;, min_buys1h: Option&lt;Option&lt;String&gt;&gt;, max_buys1h: Option&lt;Option&lt;String&gt;&gt;, min_buys6h: Option&lt;Option&lt;String&gt;&gt;, max_buys6h: Option&lt;Option&lt;String&gt;&gt;, min_buys24h: Option&lt;Option&lt;String&gt;&gt;, max_buys24h: Option&lt;Option&lt;String&gt;&gt;, min_sells5m: Option&lt;Option&lt;String&gt;&gt;, max_sells5m: Option&lt;Option&lt;String&gt;&gt;, min_sells1h: Option&lt;Option&lt;String&gt;&gt;, max_sells1h: Option&lt;Option&lt;String&gt;&gt;, min_sells6h: Option&lt;Option&lt;String&gt;&gt;, max_sells6h: Option&lt;Option&lt;String&gt;&gt;, min_sells24h: Option&lt;Option&lt;String&gt;&gt;, max_sells24h: Option&lt;Option&lt;String&gt;&gt;, min_txns5m: Option&lt;Option&lt;String&gt;&gt;, max_txns5m: Option&lt;Option&lt;String&gt;&gt;, min_txns1h: Option&lt;Option&lt;String&gt;&gt;, max_txns1h: Option&lt;Option&lt;String&gt;&gt;, min_txns6h: Option&lt;Option&lt;String&gt;&gt;, max_txns6h: Option&lt;Option&lt;String&gt;&gt;, min_txns24h: Option&lt;Option&lt;String&gt;&gt;, max_txns24h: Option&lt;Option&lt;String&gt;&gt;, min_volume5m: Option&lt;Option&lt;String&gt;&gt;, max_volume5m: Option&lt;Option&lt;String&gt;&gt;, min_volume1h: Option&lt;Option&lt;String&gt;&gt;, max_volume1h: Option&lt;Option&lt;String&gt;&gt;, min_volume6h: Option&lt;Option&lt;String&gt;&gt;, max_volume6h: Option&lt;Option&lt;String&gt;&gt;, min_volume24h: Option&lt;Option&lt;String&gt;&gt;, max_volume24h: Option&lt;Option&lt;String&gt;&gt;, min_price_change5m: Option&lt;Option&lt;String&gt;&gt;, max_price_change5m: Option&lt;Option&lt;String&gt;&gt;, min_price_change1h: Option&lt;Option&lt;String&gt;&gt;, max_price_change1h: Option&lt;Option&lt;String&gt;&gt;, min_price_change6h: Option&lt;Option&lt;String&gt;&gt;, max_price_change6h: Option&lt;Option&lt;String&gt;&gt;, min_price_change24h: Option&lt;Option&lt;String&gt;&gt;, max_price_change24h: Option&lt;Option&lt;String&gt;&gt;, has_website: Option&lt;Option&lt;bool&gt;&gt;, has_twitter: Option&lt;Option&lt;bool&gt;&gt;, has_telegram: Option&lt;Option&lt;bool&gt;&gt;, has_discord: Option&lt;Option&lt;bool&gt;&gt;, has_any_social: Option&lt;Option&lt;bool&gt;&gt;, min_snipers: Option&lt;Option&lt;String&gt;&gt;, max_snipers: Option&lt;Option&lt;String&gt;&gt;, min_bundlers: Option&lt;Option&lt;String&gt;&gt;, max_bundlers: Option&lt;Option&lt;String&gt;&gt;, min_insiders: Option&lt;Option&lt;String&gt;&gt;, max_insiders: Option&lt;Option&lt;String&gt;&gt;, min_traders: Option&lt;Option&lt;String&gt;&gt;, max_traders: Option&lt;Option&lt;String&gt;&gt;, min_sniper_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_sniper_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_bundler_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_bundler_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_insider_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_insider_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_trader_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_trader_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_dev_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_dev_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_top10holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_top10holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_call_count: Option&lt;Option&lt;String&gt;&gt;, max_call_count: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;ScannerResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .scanner_v2
        .scanner_new(
            &ScannerNewQueryRequest {
                page: None,
                rank_by: None,
                order_by: None,
                time_frame: None,
                chain: None,
                platforms: vec![],
                dex_paid: None,
                freeze_authority_disabled: None,
                mint_authority_disabled: None,
                is_renounced: None,
                is_verified: None,
                lp_locked: None,
                not_honeypot: None,
                not_proxy: None,
                hide_bonding_curve: None,
                hide_bonding_curve_graduated: None,
                max_dev_wallet_percent: None,
                max_wallet_percent: None,
                max_tx_percent: None,
                min_market_cap: None,
                max_market_cap: None,
                min_liquidity: None,
                max_liquidity: None,
                min_age_hours: None,
                max_age_hours: None,
                max_buy_tax: None,
                max_sell_tax: None,
                max_transfer_tax: None,
                min_buys5m: None,
                max_buys5m: None,
                min_buys1h: None,
                max_buys1h: None,
                min_buys6h: None,
                max_buys6h: None,
                min_buys24h: None,
                max_buys24h: None,
                min_sells5m: None,
                max_sells5m: None,
                min_sells1h: None,
                max_sells1h: None,
                min_sells6h: None,
                max_sells6h: None,
                min_sells24h: None,
                max_sells24h: None,
                min_txns5m: None,
                max_txns5m: None,
                min_txns1h: None,
                max_txns1h: None,
                min_txns6h: None,
                max_txns6h: None,
                min_txns24h: None,
                max_txns24h: None,
                min_volume5m: None,
                max_volume5m: None,
                min_volume1h: None,
                max_volume1h: None,
                min_volume6h: None,
                max_volume6h: None,
                min_volume24h: None,
                max_volume24h: None,
                min_price_change5m: None,
                max_price_change5m: None,
                min_price_change1h: None,
                max_price_change1h: None,
                min_price_change6h: None,
                max_price_change6h: None,
                min_price_change24h: None,
                max_price_change24h: None,
                has_website: None,
                has_twitter: None,
                has_telegram: None,
                has_discord: None,
                has_any_social: None,
                min_snipers: None,
                max_snipers: None,
                min_bundlers: None,
                max_bundlers: None,
                min_insiders: None,
                max_insiders: None,
                min_traders: None,
                max_traders: None,
                min_sniper_holding_pct: None,
                max_sniper_holding_pct: None,
                min_bundler_holding_pct: None,
                max_bundler_holding_pct: None,
                min_insider_holding_pct: None,
                max_insider_holding_pct: None,
                min_trader_holding_pct: None,
                max_trader_holding_pct: None,
                min_dev_holding_pct: None,
                max_dev_holding_pct: None,
                min_top10holding_pct: None,
                max_top10holding_pct: None,
                callers: vec![],
                algos: vec![],
                telegram_connections: vec![],
                telegram_senders: vec![],
                wallets: vec![],
                min_call_count: None,
                max_call_count: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**rank_by:** `Option<RankBy>` 
    
</dd>
</dl>

<dl>
<dd>

**order_by:** `Option<OrderBy>` 
    
</dd>
</dl>

<dl>
<dd>

**time_frame:** `Option<TimeFrame>` 
    
</dd>
</dl>

<dl>
<dd>

**chain:** `Option<SupportedChainName>` 
    
</dd>
</dl>

<dl>
<dd>

**platforms:** `Option<DexFilter>` 
    
</dd>
</dl>

<dl>
<dd>

**dex_paid:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**freeze_authority_disabled:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**mint_authority_disabled:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**is_renounced:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**is_verified:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**lp_locked:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**not_honeypot:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**not_proxy:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**hide_bonding_curve:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**hide_bonding_curve_graduated:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**max_dev_wallet_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_wallet_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_tx_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_market_cap:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_market_cap:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_liquidity:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_liquidity:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_age_hours:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_age_hours:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buy_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sell_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_transfer_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**has_website:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_twitter:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_telegram:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_discord:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_any_social:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**min_snipers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_snipers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_bundlers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_bundlers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_insiders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_insiders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_traders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_traders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sniper_holding_pct:** `Option<String>` — Minimum percentage of total supply held by snipers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_sniper_holding_pct:** `Option<String>` — Maximum percentage of total supply held by snipers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_bundler_holding_pct:** `Option<String>` — Minimum percentage of total supply held by bundlers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_bundler_holding_pct:** `Option<String>` — Maximum percentage of total supply held by bundlers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_insider_holding_pct:** `Option<String>` — Minimum percentage of total supply held by insiders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_insider_holding_pct:** `Option<String>` — Maximum percentage of total supply held by insiders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_trader_holding_pct:** `Option<String>` — Minimum percentage of total supply held by traders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_trader_holding_pct:** `Option<String>` — Maximum percentage of total supply held by traders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_dev_holding_pct:** `Option<String>` — Minimum percentage of total supply held by the dev wallet (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_dev_holding_pct:** `Option<String>` — Maximum percentage of total supply held by the dev wallet (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_top10holding_pct:** `Option<String>` — Minimum percentage of total supply held by top 10 wallets (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_top10holding_pct:** `Option<String>` — Maximum percentage of total supply held by top 10 wallets (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**callers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**algos:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**telegram_connections:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**telegram_senders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**wallets:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_call_count:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_call_count:** `Option<String>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.scanner_v2.<a href="/src/api/resources/scanner_v2/client.rs">scanner_search</a>(q: Option&lt;String&gt;, chain: Option&lt;Option&lt;SupportedChainName&gt;&gt;, time_frame: Option&lt;Option&lt;TimeFrame&gt;&gt;) -> Result&lt;SearchResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .scanner_v2
        .scanner_search(
            &ScannerSearchQueryRequest {
                q: "q".to_string(),
                chain: None,
                time_frame: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**q:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**chain:** `Option<SupportedChainName>` 
    
</dd>
</dl>

<dl>
<dd>

**time_frame:** `Option<TimeFrame>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.scanner_v2.<a href="/src/api/resources/scanner_v2/client.rs">scanner_trenches</a>(phase: Option&lt;TrenchesPhase&gt;, page: Option&lt;Option&lt;i64&gt;&gt;, rank_by: Option&lt;Option&lt;RankBy&gt;&gt;, order_by: Option&lt;Option&lt;OrderBy&gt;&gt;, time_frame: Option&lt;Option&lt;TimeFrame&gt;&gt;, chain: Option&lt;Option&lt;SupportedChainName&gt;&gt;, dex_paid: Option&lt;Option&lt;bool&gt;&gt;, freeze_authority_disabled: Option&lt;Option&lt;bool&gt;&gt;, mint_authority_disabled: Option&lt;Option&lt;bool&gt;&gt;, is_renounced: Option&lt;Option&lt;bool&gt;&gt;, is_verified: Option&lt;Option&lt;bool&gt;&gt;, lp_locked: Option&lt;Option&lt;bool&gt;&gt;, not_honeypot: Option&lt;Option&lt;bool&gt;&gt;, not_proxy: Option&lt;Option&lt;bool&gt;&gt;, hide_bonding_curve: Option&lt;Option&lt;bool&gt;&gt;, hide_bonding_curve_graduated: Option&lt;Option&lt;bool&gt;&gt;, max_dev_wallet_percent: Option&lt;Option&lt;String&gt;&gt;, max_wallet_percent: Option&lt;Option&lt;String&gt;&gt;, max_tx_percent: Option&lt;Option&lt;String&gt;&gt;, min_market_cap: Option&lt;Option&lt;String&gt;&gt;, max_market_cap: Option&lt;Option&lt;String&gt;&gt;, min_liquidity: Option&lt;Option&lt;String&gt;&gt;, max_liquidity: Option&lt;Option&lt;String&gt;&gt;, min_age_hours: Option&lt;Option&lt;String&gt;&gt;, max_age_hours: Option&lt;Option&lt;String&gt;&gt;, max_buy_tax: Option&lt;Option&lt;String&gt;&gt;, max_sell_tax: Option&lt;Option&lt;String&gt;&gt;, max_transfer_tax: Option&lt;Option&lt;String&gt;&gt;, min_buys5m: Option&lt;Option&lt;String&gt;&gt;, max_buys5m: Option&lt;Option&lt;String&gt;&gt;, min_buys1h: Option&lt;Option&lt;String&gt;&gt;, max_buys1h: Option&lt;Option&lt;String&gt;&gt;, min_buys6h: Option&lt;Option&lt;String&gt;&gt;, max_buys6h: Option&lt;Option&lt;String&gt;&gt;, min_buys24h: Option&lt;Option&lt;String&gt;&gt;, max_buys24h: Option&lt;Option&lt;String&gt;&gt;, min_sells5m: Option&lt;Option&lt;String&gt;&gt;, max_sells5m: Option&lt;Option&lt;String&gt;&gt;, min_sells1h: Option&lt;Option&lt;String&gt;&gt;, max_sells1h: Option&lt;Option&lt;String&gt;&gt;, min_sells6h: Option&lt;Option&lt;String&gt;&gt;, max_sells6h: Option&lt;Option&lt;String&gt;&gt;, min_sells24h: Option&lt;Option&lt;String&gt;&gt;, max_sells24h: Option&lt;Option&lt;String&gt;&gt;, min_txns5m: Option&lt;Option&lt;String&gt;&gt;, max_txns5m: Option&lt;Option&lt;String&gt;&gt;, min_txns1h: Option&lt;Option&lt;String&gt;&gt;, max_txns1h: Option&lt;Option&lt;String&gt;&gt;, min_txns6h: Option&lt;Option&lt;String&gt;&gt;, max_txns6h: Option&lt;Option&lt;String&gt;&gt;, min_txns24h: Option&lt;Option&lt;String&gt;&gt;, max_txns24h: Option&lt;Option&lt;String&gt;&gt;, min_volume5m: Option&lt;Option&lt;String&gt;&gt;, max_volume5m: Option&lt;Option&lt;String&gt;&gt;, min_volume1h: Option&lt;Option&lt;String&gt;&gt;, max_volume1h: Option&lt;Option&lt;String&gt;&gt;, min_volume6h: Option&lt;Option&lt;String&gt;&gt;, max_volume6h: Option&lt;Option&lt;String&gt;&gt;, min_volume24h: Option&lt;Option&lt;String&gt;&gt;, max_volume24h: Option&lt;Option&lt;String&gt;&gt;, min_price_change5m: Option&lt;Option&lt;String&gt;&gt;, max_price_change5m: Option&lt;Option&lt;String&gt;&gt;, min_price_change1h: Option&lt;Option&lt;String&gt;&gt;, max_price_change1h: Option&lt;Option&lt;String&gt;&gt;, min_price_change6h: Option&lt;Option&lt;String&gt;&gt;, max_price_change6h: Option&lt;Option&lt;String&gt;&gt;, min_price_change24h: Option&lt;Option&lt;String&gt;&gt;, max_price_change24h: Option&lt;Option&lt;String&gt;&gt;, has_website: Option&lt;Option&lt;bool&gt;&gt;, has_twitter: Option&lt;Option&lt;bool&gt;&gt;, has_telegram: Option&lt;Option&lt;bool&gt;&gt;, has_discord: Option&lt;Option&lt;bool&gt;&gt;, has_any_social: Option&lt;Option&lt;bool&gt;&gt;, min_snipers: Option&lt;Option&lt;String&gt;&gt;, max_snipers: Option&lt;Option&lt;String&gt;&gt;, min_bundlers: Option&lt;Option&lt;String&gt;&gt;, max_bundlers: Option&lt;Option&lt;String&gt;&gt;, min_insiders: Option&lt;Option&lt;String&gt;&gt;, max_insiders: Option&lt;Option&lt;String&gt;&gt;, min_traders: Option&lt;Option&lt;String&gt;&gt;, max_traders: Option&lt;Option&lt;String&gt;&gt;, min_sniper_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_sniper_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_bundler_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_bundler_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_insider_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_insider_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_trader_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_trader_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_dev_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_dev_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_top10holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_top10holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_call_count: Option&lt;Option&lt;String&gt;&gt;, max_call_count: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;ScannerResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Returns bonding-curve (meme) tokens filtered by lifecycle phase. Any supplied filter parameter overrides the phase default for that field. Forced parameters cannot be overridden.

**Platform defaults (all phases, overridable):** `platforms=PUMPFUN&platforms=MOONSHOT&platforms=RAYDIUM_LAUNCH&platforms=METEORA_BONDING_CURVE&platforms=FOURMEME_V2&platforms=LETS_BONK&platforms=BELIEVE&platforms=BAGS`

***

**`new`** — Newly created bonding-curve tokens.
| Param | Value | Forced? |
|---|---|---|
| `rankBy` | `age` | yes |
| `orderBy` | `desc` | yes |

***

**`graduating`** — Tokens approaching graduation.
| Param | Value | Forced? |
|---|---|---|
| `rankBy` | `migration` | yes |
| `orderBy` | `desc` | yes |
| `hideBondingCurveGraduated` | `true` | yes |
| `maxAgeHours` | `24` | no |
| `minTxns1h` | `1` | no |
| `minBuys1h` | `1` | no |
| `minVolume1h` | `10` | no |

***

**`graduated`** — Recently graduated tokens (must have migrated from a bonding curve).
| Param | Value | Forced? |
|---|---|---|
| `rankBy` | `age` | yes |
| `orderBy` | `desc` | yes |
| `hideBondingCurve` | `true` | yes |
| `requireGraduated` | `true` | yes |
| `maxAgeHours` | `24` | no |
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .scanner_v2
        .scanner_trenches(
            &ScannerTrenchesQueryRequest {
                phase: TrenchesPhase::New,
                page: None,
                rank_by: None,
                order_by: None,
                time_frame: None,
                chain: None,
                platforms: vec![],
                dex_paid: None,
                freeze_authority_disabled: None,
                mint_authority_disabled: None,
                is_renounced: None,
                is_verified: None,
                lp_locked: None,
                not_honeypot: None,
                not_proxy: None,
                hide_bonding_curve: None,
                hide_bonding_curve_graduated: None,
                max_dev_wallet_percent: None,
                max_wallet_percent: None,
                max_tx_percent: None,
                min_market_cap: None,
                max_market_cap: None,
                min_liquidity: None,
                max_liquidity: None,
                min_age_hours: None,
                max_age_hours: None,
                max_buy_tax: None,
                max_sell_tax: None,
                max_transfer_tax: None,
                min_buys5m: None,
                max_buys5m: None,
                min_buys1h: None,
                max_buys1h: None,
                min_buys6h: None,
                max_buys6h: None,
                min_buys24h: None,
                max_buys24h: None,
                min_sells5m: None,
                max_sells5m: None,
                min_sells1h: None,
                max_sells1h: None,
                min_sells6h: None,
                max_sells6h: None,
                min_sells24h: None,
                max_sells24h: None,
                min_txns5m: None,
                max_txns5m: None,
                min_txns1h: None,
                max_txns1h: None,
                min_txns6h: None,
                max_txns6h: None,
                min_txns24h: None,
                max_txns24h: None,
                min_volume5m: None,
                max_volume5m: None,
                min_volume1h: None,
                max_volume1h: None,
                min_volume6h: None,
                max_volume6h: None,
                min_volume24h: None,
                max_volume24h: None,
                min_price_change5m: None,
                max_price_change5m: None,
                min_price_change1h: None,
                max_price_change1h: None,
                min_price_change6h: None,
                max_price_change6h: None,
                min_price_change24h: None,
                max_price_change24h: None,
                has_website: None,
                has_twitter: None,
                has_telegram: None,
                has_discord: None,
                has_any_social: None,
                min_snipers: None,
                max_snipers: None,
                min_bundlers: None,
                max_bundlers: None,
                min_insiders: None,
                max_insiders: None,
                min_traders: None,
                max_traders: None,
                min_sniper_holding_pct: None,
                max_sniper_holding_pct: None,
                min_bundler_holding_pct: None,
                max_bundler_holding_pct: None,
                min_insider_holding_pct: None,
                max_insider_holding_pct: None,
                min_trader_holding_pct: None,
                max_trader_holding_pct: None,
                min_dev_holding_pct: None,
                max_dev_holding_pct: None,
                min_top10holding_pct: None,
                max_top10holding_pct: None,
                callers: vec![],
                algos: vec![],
                telegram_connections: vec![],
                telegram_senders: vec![],
                wallets: vec![],
                min_call_count: None,
                max_call_count: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**phase:** `TrenchesPhase` — Bonding-curve lifecycle phase (required)
    
</dd>
</dl>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**rank_by:** `Option<RankBy>` 
    
</dd>
</dl>

<dl>
<dd>

**order_by:** `Option<OrderBy>` 
    
</dd>
</dl>

<dl>
<dd>

**time_frame:** `Option<TimeFrame>` 
    
</dd>
</dl>

<dl>
<dd>

**chain:** `Option<SupportedChainName>` 
    
</dd>
</dl>

<dl>
<dd>

**platforms:** `Option<DexFilter>` 
    
</dd>
</dl>

<dl>
<dd>

**dex_paid:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**freeze_authority_disabled:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**mint_authority_disabled:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**is_renounced:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**is_verified:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**lp_locked:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**not_honeypot:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**not_proxy:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**hide_bonding_curve:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**hide_bonding_curve_graduated:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**max_dev_wallet_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_wallet_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_tx_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_market_cap:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_market_cap:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_liquidity:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_liquidity:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_age_hours:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_age_hours:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buy_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sell_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_transfer_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**has_website:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_twitter:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_telegram:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_discord:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_any_social:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**min_snipers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_snipers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_bundlers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_bundlers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_insiders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_insiders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_traders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_traders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sniper_holding_pct:** `Option<String>` — Minimum percentage of total supply held by snipers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_sniper_holding_pct:** `Option<String>` — Maximum percentage of total supply held by snipers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_bundler_holding_pct:** `Option<String>` — Minimum percentage of total supply held by bundlers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_bundler_holding_pct:** `Option<String>` — Maximum percentage of total supply held by bundlers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_insider_holding_pct:** `Option<String>` — Minimum percentage of total supply held by insiders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_insider_holding_pct:** `Option<String>` — Maximum percentage of total supply held by insiders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_trader_holding_pct:** `Option<String>` — Minimum percentage of total supply held by traders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_trader_holding_pct:** `Option<String>` — Maximum percentage of total supply held by traders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_dev_holding_pct:** `Option<String>` — Minimum percentage of total supply held by the dev wallet (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_dev_holding_pct:** `Option<String>` — Maximum percentage of total supply held by the dev wallet (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_top10holding_pct:** `Option<String>` — Minimum percentage of total supply held by top 10 wallets (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_top10holding_pct:** `Option<String>` — Maximum percentage of total supply held by top 10 wallets (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**callers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**algos:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**telegram_connections:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**telegram_senders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**wallets:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_call_count:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_call_count:** `Option<String>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.scanner_v2.<a href="/src/api/resources/scanner_v2/client.rs">scanner_volume</a>(page: Option&lt;Option&lt;i64&gt;&gt;, rank_by: Option&lt;Option&lt;RankBy&gt;&gt;, order_by: Option&lt;Option&lt;OrderBy&gt;&gt;, time_frame: Option&lt;Option&lt;TimeFrame&gt;&gt;, chain: Option&lt;Option&lt;SupportedChainName&gt;&gt;, dex_paid: Option&lt;Option&lt;bool&gt;&gt;, freeze_authority_disabled: Option&lt;Option&lt;bool&gt;&gt;, mint_authority_disabled: Option&lt;Option&lt;bool&gt;&gt;, is_renounced: Option&lt;Option&lt;bool&gt;&gt;, is_verified: Option&lt;Option&lt;bool&gt;&gt;, lp_locked: Option&lt;Option&lt;bool&gt;&gt;, not_honeypot: Option&lt;Option&lt;bool&gt;&gt;, not_proxy: Option&lt;Option&lt;bool&gt;&gt;, hide_bonding_curve: Option&lt;Option&lt;bool&gt;&gt;, hide_bonding_curve_graduated: Option&lt;Option&lt;bool&gt;&gt;, max_dev_wallet_percent: Option&lt;Option&lt;String&gt;&gt;, max_wallet_percent: Option&lt;Option&lt;String&gt;&gt;, max_tx_percent: Option&lt;Option&lt;String&gt;&gt;, min_market_cap: Option&lt;Option&lt;String&gt;&gt;, max_market_cap: Option&lt;Option&lt;String&gt;&gt;, min_liquidity: Option&lt;Option&lt;String&gt;&gt;, max_liquidity: Option&lt;Option&lt;String&gt;&gt;, min_age_hours: Option&lt;Option&lt;String&gt;&gt;, max_age_hours: Option&lt;Option&lt;String&gt;&gt;, max_buy_tax: Option&lt;Option&lt;String&gt;&gt;, max_sell_tax: Option&lt;Option&lt;String&gt;&gt;, max_transfer_tax: Option&lt;Option&lt;String&gt;&gt;, min_buys5m: Option&lt;Option&lt;String&gt;&gt;, max_buys5m: Option&lt;Option&lt;String&gt;&gt;, min_buys1h: Option&lt;Option&lt;String&gt;&gt;, max_buys1h: Option&lt;Option&lt;String&gt;&gt;, min_buys6h: Option&lt;Option&lt;String&gt;&gt;, max_buys6h: Option&lt;Option&lt;String&gt;&gt;, min_buys24h: Option&lt;Option&lt;String&gt;&gt;, max_buys24h: Option&lt;Option&lt;String&gt;&gt;, min_sells5m: Option&lt;Option&lt;String&gt;&gt;, max_sells5m: Option&lt;Option&lt;String&gt;&gt;, min_sells1h: Option&lt;Option&lt;String&gt;&gt;, max_sells1h: Option&lt;Option&lt;String&gt;&gt;, min_sells6h: Option&lt;Option&lt;String&gt;&gt;, max_sells6h: Option&lt;Option&lt;String&gt;&gt;, min_sells24h: Option&lt;Option&lt;String&gt;&gt;, max_sells24h: Option&lt;Option&lt;String&gt;&gt;, min_txns5m: Option&lt;Option&lt;String&gt;&gt;, max_txns5m: Option&lt;Option&lt;String&gt;&gt;, min_txns1h: Option&lt;Option&lt;String&gt;&gt;, max_txns1h: Option&lt;Option&lt;String&gt;&gt;, min_txns6h: Option&lt;Option&lt;String&gt;&gt;, max_txns6h: Option&lt;Option&lt;String&gt;&gt;, min_txns24h: Option&lt;Option&lt;String&gt;&gt;, max_txns24h: Option&lt;Option&lt;String&gt;&gt;, min_volume5m: Option&lt;Option&lt;String&gt;&gt;, max_volume5m: Option&lt;Option&lt;String&gt;&gt;, min_volume1h: Option&lt;Option&lt;String&gt;&gt;, max_volume1h: Option&lt;Option&lt;String&gt;&gt;, min_volume6h: Option&lt;Option&lt;String&gt;&gt;, max_volume6h: Option&lt;Option&lt;String&gt;&gt;, min_volume24h: Option&lt;Option&lt;String&gt;&gt;, max_volume24h: Option&lt;Option&lt;String&gt;&gt;, min_price_change5m: Option&lt;Option&lt;String&gt;&gt;, max_price_change5m: Option&lt;Option&lt;String&gt;&gt;, min_price_change1h: Option&lt;Option&lt;String&gt;&gt;, max_price_change1h: Option&lt;Option&lt;String&gt;&gt;, min_price_change6h: Option&lt;Option&lt;String&gt;&gt;, max_price_change6h: Option&lt;Option&lt;String&gt;&gt;, min_price_change24h: Option&lt;Option&lt;String&gt;&gt;, max_price_change24h: Option&lt;Option&lt;String&gt;&gt;, has_website: Option&lt;Option&lt;bool&gt;&gt;, has_twitter: Option&lt;Option&lt;bool&gt;&gt;, has_telegram: Option&lt;Option&lt;bool&gt;&gt;, has_discord: Option&lt;Option&lt;bool&gt;&gt;, has_any_social: Option&lt;Option&lt;bool&gt;&gt;, min_snipers: Option&lt;Option&lt;String&gt;&gt;, max_snipers: Option&lt;Option&lt;String&gt;&gt;, min_bundlers: Option&lt;Option&lt;String&gt;&gt;, max_bundlers: Option&lt;Option&lt;String&gt;&gt;, min_insiders: Option&lt;Option&lt;String&gt;&gt;, max_insiders: Option&lt;Option&lt;String&gt;&gt;, min_traders: Option&lt;Option&lt;String&gt;&gt;, max_traders: Option&lt;Option&lt;String&gt;&gt;, min_sniper_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_sniper_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_bundler_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_bundler_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_insider_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_insider_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_trader_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_trader_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_dev_holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_dev_holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_top10holding_pct: Option&lt;Option&lt;String&gt;&gt;, max_top10holding_pct: Option&lt;Option&lt;String&gt;&gt;, min_call_count: Option&lt;Option&lt;String&gt;&gt;, max_call_count: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;ScannerResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .scanner_v2
        .scanner_volume(
            &ScannerVolumeQueryRequest {
                page: None,
                rank_by: None,
                order_by: None,
                time_frame: None,
                chain: None,
                platforms: vec![],
                dex_paid: None,
                freeze_authority_disabled: None,
                mint_authority_disabled: None,
                is_renounced: None,
                is_verified: None,
                lp_locked: None,
                not_honeypot: None,
                not_proxy: None,
                hide_bonding_curve: None,
                hide_bonding_curve_graduated: None,
                max_dev_wallet_percent: None,
                max_wallet_percent: None,
                max_tx_percent: None,
                min_market_cap: None,
                max_market_cap: None,
                min_liquidity: None,
                max_liquidity: None,
                min_age_hours: None,
                max_age_hours: None,
                max_buy_tax: None,
                max_sell_tax: None,
                max_transfer_tax: None,
                min_buys5m: None,
                max_buys5m: None,
                min_buys1h: None,
                max_buys1h: None,
                min_buys6h: None,
                max_buys6h: None,
                min_buys24h: None,
                max_buys24h: None,
                min_sells5m: None,
                max_sells5m: None,
                min_sells1h: None,
                max_sells1h: None,
                min_sells6h: None,
                max_sells6h: None,
                min_sells24h: None,
                max_sells24h: None,
                min_txns5m: None,
                max_txns5m: None,
                min_txns1h: None,
                max_txns1h: None,
                min_txns6h: None,
                max_txns6h: None,
                min_txns24h: None,
                max_txns24h: None,
                min_volume5m: None,
                max_volume5m: None,
                min_volume1h: None,
                max_volume1h: None,
                min_volume6h: None,
                max_volume6h: None,
                min_volume24h: None,
                max_volume24h: None,
                min_price_change5m: None,
                max_price_change5m: None,
                min_price_change1h: None,
                max_price_change1h: None,
                min_price_change6h: None,
                max_price_change6h: None,
                min_price_change24h: None,
                max_price_change24h: None,
                has_website: None,
                has_twitter: None,
                has_telegram: None,
                has_discord: None,
                has_any_social: None,
                min_snipers: None,
                max_snipers: None,
                min_bundlers: None,
                max_bundlers: None,
                min_insiders: None,
                max_insiders: None,
                min_traders: None,
                max_traders: None,
                min_sniper_holding_pct: None,
                max_sniper_holding_pct: None,
                min_bundler_holding_pct: None,
                max_bundler_holding_pct: None,
                min_insider_holding_pct: None,
                max_insider_holding_pct: None,
                min_trader_holding_pct: None,
                max_trader_holding_pct: None,
                min_dev_holding_pct: None,
                max_dev_holding_pct: None,
                min_top10holding_pct: None,
                max_top10holding_pct: None,
                callers: vec![],
                algos: vec![],
                telegram_connections: vec![],
                telegram_senders: vec![],
                wallets: vec![],
                min_call_count: None,
                max_call_count: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**rank_by:** `Option<RankBy>` 
    
</dd>
</dl>

<dl>
<dd>

**order_by:** `Option<OrderBy>` 
    
</dd>
</dl>

<dl>
<dd>

**time_frame:** `Option<TimeFrame>` 
    
</dd>
</dl>

<dl>
<dd>

**chain:** `Option<SupportedChainName>` 
    
</dd>
</dl>

<dl>
<dd>

**platforms:** `Option<DexFilter>` 
    
</dd>
</dl>

<dl>
<dd>

**dex_paid:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**freeze_authority_disabled:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**mint_authority_disabled:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**is_renounced:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**is_verified:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**lp_locked:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**not_honeypot:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**not_proxy:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**hide_bonding_curve:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**hide_bonding_curve_graduated:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**max_dev_wallet_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_wallet_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_tx_percent:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_market_cap:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_market_cap:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_liquidity:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_liquidity:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_age_hours:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_age_hours:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buy_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sell_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_transfer_tax:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_txns24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_txns24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_volume24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_volume24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change5m:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change1h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change6h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price_change24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price_change24h:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**has_website:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_twitter:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_telegram:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_discord:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**has_any_social:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**min_snipers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_snipers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_bundlers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_bundlers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_insiders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_insiders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_traders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_traders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sniper_holding_pct:** `Option<String>` — Minimum percentage of total supply held by snipers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_sniper_holding_pct:** `Option<String>` — Maximum percentage of total supply held by snipers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_bundler_holding_pct:** `Option<String>` — Minimum percentage of total supply held by bundlers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_bundler_holding_pct:** `Option<String>` — Maximum percentage of total supply held by bundlers (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_insider_holding_pct:** `Option<String>` — Minimum percentage of total supply held by insiders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_insider_holding_pct:** `Option<String>` — Maximum percentage of total supply held by insiders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_trader_holding_pct:** `Option<String>` — Minimum percentage of total supply held by traders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_trader_holding_pct:** `Option<String>` — Maximum percentage of total supply held by traders (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_dev_holding_pct:** `Option<String>` — Minimum percentage of total supply held by the dev wallet (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_dev_holding_pct:** `Option<String>` — Maximum percentage of total supply held by the dev wallet (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**min_top10holding_pct:** `Option<String>` — Minimum percentage of total supply held by top 10 wallets (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**max_top10holding_pct:** `Option<String>` — Maximum percentage of total supply held by top 10 wallets (0.00–100.00).
    
</dd>
</dl>

<dl>
<dd>

**callers:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**algos:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**telegram_connections:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**telegram_senders:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**wallets:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_call_count:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_call_count:** `Option<String>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## Telegram v2
<details><summary><code>client.telegram_v2.<a href="/src/api/resources/telegram_v2/client.rs">telegram_list_chats</a>() -> Result&lt;TelegramChatsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.telegram_v2.telegram_list_chats(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.telegram_v2.<a href="/src/api/resources/telegram_v2/client.rs">telegram_sync_chats</a>() -> Result&lt;TelegramChatsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.telegram_v2.telegram_sync_chats(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.telegram_v2.<a href="/src/api/resources/telegram_v2/client.rs">telegram_set_chat_enabled</a>(chat_id: String, request: SetEnabledRequest) -> Result&lt;SetEnabledResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .telegram_v2
        .telegram_set_chat_enabled(1000000, &SetEnabledRequest { enabled: true }, None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chat_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**enabled:** `bool` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.telegram_v2.<a href="/src/api/resources/telegram_v2/client.rs">telegram_get_filter</a>(chat_id: String) -> Result&lt;FilterResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.telegram_v2.telegram_get_filter(1000000, None).await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chat_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.telegram_v2.<a href="/src/api/resources/telegram_v2/client.rs">telegram_update_filter</a>(chat_id: String, request: UpdateFilterRequest) -> Result&lt;UpdateFilterResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .telegram_v2
        .telegram_update_filter(
            1000000,
            &UpdateFilterRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chat_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**admin:** `Option<Option<bool>>` 
    
</dd>
</dl>

<dl>
<dd>

**bot:** `Option<Option<bool>>` 
    
</dd>
</dl>

<dl>
<dd>

**forwarded:** `Option<Option<bool>>` 
    
</dd>
</dl>

<dl>
<dd>

**pinned:** `Option<Option<bool>>` 
    
</dd>
</dl>

<dl>
<dd>

**reply:** `Option<Option<bool>>` 
    
</dd>
</dl>

<dl>
<dd>

**senders:** `Option<Option<Vec<SenderEntry>>>` 
    
</dd>
</dl>

<dl>
<dd>

**topics:** `Option<Option<Vec<TopicEntry>>>` 
    
</dd>
</dl>

<dl>
<dd>

**users:** `Option<Option<bool>>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.telegram_v2.<a href="/src/api/resources/telegram_v2/client.rs">telegram_chat_participants</a>(chat_id: String) -> Result&lt;ParticipantsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .telegram_v2
        .telegram_chat_participants(1000000, None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chat_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.telegram_v2.<a href="/src/api/resources/telegram_v2/client.rs">telegram_chat_topics</a>(chat_id: String) -> Result&lt;TopicsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.telegram_v2.telegram_chat_topics(1000000, None).await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chat_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.telegram_v2.<a href="/src/api/resources/telegram_v2/client.rs">telegram_login</a>(request: LoginRequest) -> Result&lt;LoginResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .telegram_v2
        .telegram_login(
            &LoginRequest {
                phone_number: "phoneNumber".to_string(),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**phone_number:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.telegram_v2.<a href="/src/api/resources/telegram_v2/client.rs">telegram_login_status</a>() -> Result&lt;LoginStatusResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.telegram_v2.telegram_login_status(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.telegram_v2.<a href="/src/api/resources/telegram_v2/client.rs">telegram_verify_login</a>(request: VerifyLoginRequest) -> Result&lt;LoginResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .telegram_v2
        .telegram_verify_login(
            &VerifyLoginRequest {
                code: "code".to_string(),
                phone_number: "phoneNumber".to_string(),
                cloud_password: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**cloud_password:** `Option<Option<String>>` 
    
</dd>
</dl>

<dl>
<dd>

**code:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**phone_number:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.telegram_v2.<a href="/src/api/resources/telegram_v2/client.rs">telegram_logout</a>() -> Result&lt;LogoutResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.telegram_v2.telegram_logout(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## Token v2
<details><summary><code>client.token_v2.<a href="/src/api/resources/token_v2/client.rs">token_image</a>(chain: SupportedChainName, address: Address) -> Result&lt;Vec&lt;u8&gt;, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Proxied token image with CDN fallback chain. Responses are cached for 10 minutes.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .token_v2
        .token_image(
            &SupportedChainName::Eth,
            &Address("address".to_string()),
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` — Chain name
    
</dd>
</dl>

<dl>
<dd>

**address:** `Address` — Token contract address
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.token_v2.<a href="/src/api/resources/token_v2/client.rs">token_multi</a>(request: MultiTokenRequest) -> Result&lt;MultiTokenResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .token_v2
        .token_multi(
            &MultiTokenRequest {
                tokens: vec![MultiTokenLookup {
                    address: "address".to_string(),
                    chain: SupportedChainName::Eth,
                }],
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**tokens:** `Vec<MultiTokenLookup>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.token_v2.<a href="/src/api/resources/token_v2/client.rs">token_overview</a>(chain: SupportedChainName, address: String) -> Result&lt;TokenInfoResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .token_v2
        .token_overview(&SupportedChainName::Eth, &"address".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**address:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.token_v2.<a href="/src/api/resources/token_v2/client.rs">token_calls</a>(chain: SupportedChainName, address: String, page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;TokenCallsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .token_v2
        .token_calls(
            &SupportedChainName::Eth,
            &"address".to_string(),
            &TokenCallsQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` — Blockchain
    
</dd>
</dl>

<dl>
<dd>

**address:** `String` — Token or pair address
    
</dd>
</dl>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.token_v2.<a href="/src/api/resources/token_v2/client.rs">token_candles</a>(chain: SupportedChainName, address: String, frame: Option&lt;CandleFrame&gt;, to: Option&lt;Option&lt;String&gt;&gt;, count: Option&lt;Option&lt;i64&gt;&gt;, marketcap: Option&lt;Option&lt;bool&gt;&gt;) -> Result&lt;CandlesResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .token_v2
        .token_candles(
            &SupportedChainName::Eth,
            &"address".to_string(),
            &TokenCandlesQueryRequest {
                frame: CandleFrame::OneS,
                to: None,
                count: None,
                marketcap: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**address:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**frame:** `CandleFrame` 
    
</dd>
</dl>

<dl>
<dd>

**to:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**count:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**marketcap:** `Option<bool>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.token_v2.<a href="/src/api/resources/token_v2/client.rs">token_dev_tokens</a>(chain: SupportedChainName, address: String) -> Result&lt;DevTokensResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .token_v2
        .token_dev_tokens(&SupportedChainName::Eth, &"address".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**address:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.token_v2.<a href="/src/api/resources/token_v2/client.rs">token_holders</a>(chain: SupportedChainName, address: String, page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;HoldersResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .token_v2
        .token_holders(
            &SupportedChainName::Eth,
            &"address".to_string(),
            &TokenHoldersQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**address:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.token_v2.<a href="/src/api/resources/token_v2/client.rs">token_pairs</a>(chain: SupportedChainName, address: String) -> Result&lt;PairsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .token_v2
        .token_pairs(&SupportedChainName::Eth, &"address".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**address:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.token_v2.<a href="/src/api/resources/token_v2/client.rs">token_safety</a>(chain: SupportedChainName, address: String) -> Result&lt;SafetyResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .token_v2
        .token_safety(&SupportedChainName::Eth, &"address".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**address:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.token_v2.<a href="/src/api/resources/token_v2/client.rs">token_stats</a>(chain: SupportedChainName, address: String) -> Result&lt;StandaloneStatsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .token_v2
        .token_stats(&SupportedChainName::Eth, &"address".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**address:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.token_v2.<a href="/src/api/resources/token_v2/client.rs">token_traders</a>(chain: SupportedChainName, address: String, page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;, time_range: Option&lt;Option&lt;TradersTimeRange&gt;&gt;) -> Result&lt;TradersResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .token_v2
        .token_traders(
            &SupportedChainName::Eth,
            &"address".to_string(),
            &TokenTradersQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**address:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**time_range:** `Option<TradersTimeRange>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.token_v2.<a href="/src/api/resources/token_v2/client.rs">token_trades</a>(chain: SupportedChainName, address: String, page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;, type_: Option&lt;Option&lt;SwapType&gt;&gt;, min_usd: Option&lt;Option&lt;f64&gt;&gt;, max_usd: Option&lt;Option&lt;f64&gt;&gt;, maker: Option&lt;Option&lt;String&gt;&gt;, include_outlier: Option&lt;Option&lt;bool&gt;&gt;) -> Result&lt;TradesResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .token_v2
        .token_trades(
            &SupportedChainName::Eth,
            &"address".to_string(),
            &TokenTradesQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**address:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**type_:** `Option<SwapType>` 
    
</dd>
</dl>

<dl>
<dd>

**min_usd:** `Option<f64>` 
    
</dd>
</dl>

<dl>
<dd>

**max_usd:** `Option<f64>` 
    
</dd>
</dl>

<dl>
<dd>

**maker:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**include_outlier:** `Option<bool>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## Trade v2
<details><summary><code>client.trade_v2.<a href="/src/api/resources/trade_v2/client.rs">trade_list_active</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;, token: Option&lt;Option&lt;Address&gt;&gt;, chain: Option&lt;Option&lt;SupportedChainName&gt;&gt;) -> Result&lt;PaginatedTradeResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .trade_v2
        .trade_list_active(
            &TradeListActiveQueryRequest {
                token: Some(Address(
                    "So11111111111111111111111111111111111111112".to_string(),
                )),
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**token:** `Option<Address>` 
    
</dd>
</dl>

<dl>
<dd>

**chain:** `Option<SupportedChainName>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.trade_v2.<a href="/src/api/resources/trade_v2/client.rs">trade_list_completed</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;, token: Option&lt;Option&lt;Address&gt;&gt;, chain: Option&lt;Option&lt;SupportedChainName&gt;&gt;) -> Result&lt;PaginatedTradeResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .trade_v2
        .trade_list_completed(
            &TradeListCompletedQueryRequest {
                token: Some(Address(
                    "So11111111111111111111111111111111111111112".to_string(),
                )),
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**token:** `Option<Address>` 
    
</dd>
</dl>

<dl>
<dd>

**chain:** `Option<SupportedChainName>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.trade_v2.<a href="/src/api/resources/trade_v2/client.rs">trade_create_buy</a>(chain: SupportedChainName, request: CreateBuyRequest) -> Result&lt;TradeIdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .trade_v2
        .trade_create_buy(
            &SupportedChainName::Eth,
            &CreateBuyRequest {
                token_address: Address("So11111111111111111111111111111111111111112".to_string()),
                wallet_address: Address("So11111111111111111111111111111111111111112".to_string()),
                amount: None,
                config_id: None,
                is_dca: None,
                order_setting: None,
                position: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` — Target blockchain
    
</dd>
</dl>

<dl>
<dd>

**amount:** `Option<Option<SwapAmountType>>` 
    
</dd>
</dl>

<dl>
<dd>

**config_id:** `Option<Option<String>>` — ID of a saved trade config preset. Mutually exclusive with `position`. The config's position settings are used and cannot be overridden; pass `amount` to override the config's default buy amount.
    
</dd>
</dl>

<dl>
<dd>

**is_dca:** `Option<Option<bool>>` 
    
</dd>
</dl>

<dl>
<dd>

**order_setting:** `Option<Option<V2OrderSetting>>` 
    
</dd>
</dl>

<dl>
<dd>

**position:** `Option<Option<V2PositionRequest>>` 
    
</dd>
</dl>

<dl>
<dd>

**token_address:** `Address` 
    
</dd>
</dl>

<dl>
<dd>

**wallet_address:** `Address` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.trade_v2.<a href="/src/api/resources/trade_v2/client.rs">trade_get_fee_estimate</a>(chain: SupportedChainName, type_: Option&lt;GasPriceType&gt;) -> Result&lt;FeeEstimateResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .trade_v2
        .trade_get_fee_estimate(
            &SupportedChainName::Eth,
            &TradeGetFeeEstimateQueryRequest {
                r#type: GasPriceType::Low,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` — Target blockchain
    
</dd>
</dl>

<dl>
<dd>

**type_:** `GasPriceType` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.trade_v2.<a href="/src/api/resources/trade_v2/client.rs">trade_create_sell</a>(chain: SupportedChainName, request: CreateSellRequest) -> Result&lt;TradeIdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .trade_v2
        .trade_create_sell(
            &SupportedChainName::Eth,
            &CreateSellRequest {
                sell_type: CreateSellType::FromTrade {
                    data: CreateSellTypeFromTrade {
                        percent_of_trade: StringEncodedDecimal("1234567890.123456789".to_string()),
                        trade_id: 1000000,
                        ..Default::default()
                    },
                },
                token_address: Address("So11111111111111111111111111111111111111112".to_string()),
                execution_settings: None,
                wallet_address: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` — Target blockchain
    
</dd>
</dl>

<dl>
<dd>

**execution_settings:** `Option<Option<SellExecutionSettings>>` 
    
</dd>
</dl>

<dl>
<dd>

**sell_type:** `CreateSellType` 
    
</dd>
</dl>

<dl>
<dd>

**token_address:** `Address` 
    
</dd>
</dl>

<dl>
<dd>

**wallet_address:** `Option<Option<Address>>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.trade_v2.<a href="/src/api/resources/trade_v2/client.rs">trade_get</a>(trade_id: String) -> Result&lt;TradeResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.trade_v2.trade_get(1000000, None).await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**trade_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.trade_v2.<a href="/src/api/resources/trade_v2/client.rs">trade_abort</a>(trade_id: String) -> Result&lt;TradeIdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.trade_v2.trade_abort(1000000, None).await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**trade_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.trade_v2.<a href="/src/api/resources/trade_v2/client.rs">trade_dismiss</a>(trade_id: String) -> Result&lt;TradeIdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.trade_v2.trade_dismiss(1000000, None).await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**trade_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.trade_v2.<a href="/src/api/resources/trade_v2/client.rs">trade_update_position</a>(trade_id: String, request: PartialPosition) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .trade_v2
        .trade_update_position(
            1000000,
            &PartialPosition {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**trade_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.trade_v2.<a href="/src/api/resources/trade_v2/client.rs">trade_update_stop_loss</a>(trade_id: String, request: UpdateStopLossRequest) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .trade_v2
        .trade_update_stop_loss(
            1000000,
            &UpdateStopLossRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**trade_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.trade_v2.<a href="/src/api/resources/trade_v2/client.rs">trade_add_target</a>(trade_id: String, request: V2SellTargetType) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .trade_v2
        .trade_add_target(
            1000000,
            &V2SellTargetType::Multiple {
                data: V2SellTargetTypeMultiple {
                    multiple: HumanMultiplier(2.0),
                    percentage: HumanPercent(10.0),
                    ..Default::default()
                },
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**trade_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.trade_v2.<a href="/src/api/resources/trade_v2/client.rs">trade_delete_target</a>(trade_id: String, target_id: String) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .trade_v2
        .trade_delete_target(1000000, &"targetId".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**trade_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**target_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.trade_v2.<a href="/src/api/resources/trade_v2/client.rs">trade_update_target</a>(trade_id: String, target_id: String, request: V2SellTargetType) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .trade_v2
        .trade_update_target(
            1000000,
            &"targetId".to_string(),
            &V2SellTargetType::Multiple {
                data: V2SellTargetTypeMultiple {
                    multiple: HumanMultiplier(2.0),
                    percentage: HumanPercent(10.0),
                    ..Default::default()
                },
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**trade_id:** `String` 
    
</dd>
</dl>

<dl>
<dd>

**target_id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## User List v2
<details><summary><code>client.user_list_v2.<a href="/src/api/resources/user_list_v2/client.rs">user_list_list</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedUserListResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_list_v2
        .user_list_list(
            &UserListListQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_list_v2.<a href="/src/api/resources/user_list_v2/client.rs">user_list_create</a>(request: CreateUserListRequest) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_list_v2
        .user_list_create(
            &CreateUserListRequest {
                filter: TokenFilter {
                    ..Default::default()
                },
                name: "name".to_string(),
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_list_v2.<a href="/src/api/resources/user_list_v2/client.rs">user_list_update</a>(id: String, request: CreateUserListRequest) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_list_v2
        .user_list_update(
            &"id".to_string(),
            &CreateUserListRequest {
                filter: TokenFilter {
                    ..Default::default()
                },
                name: "name".to_string(),
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_list_v2.<a href="/src/api/resources/user_list_v2/client.rs">user_list_delete</a>(id: String) -> Result&lt;IdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_list_v2
        .user_list_delete(&"id".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**id:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## User v2
<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_get_favourites</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedFavouriteResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_get_favourites(
            &UserGetFavouritesQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_add_favourite</a>(request: AddFavouriteRequest) -> Result&lt;(), ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_add_favourite(
            &AddFavouriteRequest {
                chain: SupportedChainName::Eth,
                token_address: Address("So11111111111111111111111111111111111111112".to_string()),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**token_address:** `Address` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_remove_favourite</a>(chain: SupportedChainName, token_address: String) -> Result&lt;(), ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_remove_favourite(&SupportedChainName::Eth, &"tokenAddress".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` — Chain
    
</dd>
</dl>

<dl>
<dd>

**token_address:** `String` — Token address
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_get_followers</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedProfileResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_get_followers(
            &UserGetFollowersQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_get_following</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedProfileResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_get_following(
            &UserGetFollowingQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_get_profile</a>() -> Result&lt;ProfileResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.user_v2.user_get_profile(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_upload_profile_picture</a>(request: ProfilePictureRequest) -> Result&lt;ProfilePictureResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_upload_profile_picture(
            &ProfilePictureRequest {
                image_data: "imageData".to_string(),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**image_data:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_search</a>(query: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;Vec&lt;ProfileResponse&gt;, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_search(
            &UserSearchQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**query:** `Option<String>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_get_settings</a>() -> Result&lt;SettingsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.user_v2.user_get_settings(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_update_settings</a>(request: UpdateUserSettingsRequest) -> Result&lt;SettingsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_update_settings(
            &UpdateUserSettingsRequest {
                settings: UserSettings {
                    anonymous: true,
                    show_fees: true,
                    show_in_fiat: true,
                    use_dca: true,
                    ..Default::default()
                },
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**settings:** `UserSettings` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_get_stats</a>() -> Result&lt;TradeStatsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.user_v2.user_get_stats(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_get_trade_configs</a>() -> Result&lt;TradeConfigsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.user_v2.user_get_trade_configs(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_create_trade_config</a>(request: V2CreateTradeConfigRequest) -> Result&lt;V2TradeConfigResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Creates a new trade config preset. Max 10 configs per user. If `default` is `true`, any existing default config is automatically cleared first (only one default allowed). The default config is used as fallback when buying without explicit `configId` or `position`. Returns 409 if the name is already taken or the config limit is reached.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_create_trade_config(
            &V2CreateTradeConfigRequest {
                data: V2TradeConfig {
                    ..Default::default()
                },
                name: "name".to_string(),
                default: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**data:** `V2TradeConfig` 
    
</dd>
</dl>

<dl>
<dd>

**default:** `Option<bool>` 
    
</dd>
</dl>

<dl>
<dd>

**name:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_get_default_trade_config</a>() -> Result&lt;V2TradeConfigResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Returns the trade config marked as `default: true`, if one exists. The default config is used as a fallback when creating a buy order via `POST /v2/trade/{chain}/buy` without an explicit `configId` or `position`. Only one config can be the default at a time — setting a new default automatically clears the previous one. Returns 404 if no default is set.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use drakula_trade_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.user_v2.user_get_default_trade_config(None).await;
}
```
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_update_trade_config</a>(config_id: String, request: V2UpdateTradeConfigRequest) -> Result&lt;V2TradeConfigResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Updates an existing trade config. All fields are optional — only provided fields are changed. If `default` is set to `true`, any existing default config is automatically cleared first (only one default allowed). Setting `default` to `false` removes the default designation from this config.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_update_trade_config(
            &"configId".to_string(),
            &V2UpdateTradeConfigRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**config_id:** `String` — Trade config ID
    
</dd>
</dl>

<dl>
<dd>

**data:** `Option<Option<V2TradeConfig>>` 
    
</dd>
</dl>

<dl>
<dd>

**default:** `Option<Option<bool>>` 
    
</dd>
</dl>

<dl>
<dd>

**name:** `Option<Option<String>>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_delete_trade_config</a>(config_id: String) -> Result&lt;(), ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_delete_trade_config(&"configId".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**config_id:** `String` — Trade config ID
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_get_transaction_errors</a>(page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;, bot_id: Option&lt;Option&lt;String&gt;&gt;, bot_type: Option&lt;Option&lt;BotType&gt;&gt;) -> Result&lt;PaginatedTransactionErrorResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_get_transaction_errors(
            &UserGetTransactionErrorsQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**bot_id:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**bot_type:** `Option<BotType>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_set_username</a>(request: SetUsernameRequest) -> Result&lt;(), ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_set_username(
            &SetUsernameRequest {
                username: "username".to_string(),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**username:** `String` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_get_profile_by_id</a>(id_or_username: String) -> Result&lt;ProfileResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_get_profile_by_id(&"idOrUsername".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**id_or_username:** `String` — User ID or username
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_follow</a>(user_id: String) -> Result&lt;(), ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_follow(&"userId".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**user_id:** `String` — User ID to follow
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.user_v2.<a href="/src/api/resources/user_v2/client.rs">user_unfollow</a>(user_id: String) -> Result&lt;(), ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .user_v2
        .user_unfollow(&"userId".to_string(), None)
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**user_id:** `String` — User ID to unfollow
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## Wallet v2
<details><summary><code>client.wallet_v2.<a href="/src/api/resources/wallet_v2/client.rs">wallet_leaderboard</a>(page: Option&lt;Option&lt;i64&gt;&gt;, time_range: Option&lt;WalletTimeRange&gt;, chain: Option&lt;SupportedChainName&gt;, min_pnl: Option&lt;Option&lt;f64&gt;&gt;, max_pnl: Option&lt;Option&lt;f64&gt;&gt;, min_win_rate: Option&lt;Option&lt;f64&gt;&gt;, max_win_rate: Option&lt;Option&lt;f64&gt;&gt;, min_buys: Option&lt;Option&lt;String&gt;&gt;, max_buys: Option&lt;Option&lt;String&gt;&gt;, min_sells: Option&lt;Option&lt;String&gt;&gt;, max_sells: Option&lt;Option&lt;String&gt;&gt;, min_last_swap_minutes_ago: Option&lt;Option&lt;String&gt;&gt;, max_last_swap_minutes_ago: Option&lt;Option&lt;String&gt;&gt;, wallet_address: Option&lt;Option&lt;Address&gt;&gt;) -> Result&lt;LeaderboardResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .wallet_v2
        .wallet_leaderboard(
            &WalletLeaderboardQueryRequest {
                time_range: WalletTimeRange::OneDay,
                chain: SupportedChainName::Eth,
                wallet_address: Some(Address(
                    "So11111111111111111111111111111111111111112".to_string(),
                )),
                page: None,
                min_pnl: None,
                max_pnl: None,
                min_win_rate: None,
                max_win_rate: None,
                min_buys: None,
                max_buys: None,
                min_sells: None,
                max_sells: None,
                min_last_swap_minutes_ago: None,
                max_last_swap_minutes_ago: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**time_range:** `WalletTimeRange` 
    
</dd>
</dl>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**min_pnl:** `Option<f64>` 
    
</dd>
</dl>

<dl>
<dd>

**max_pnl:** `Option<f64>` 
    
</dd>
</dl>

<dl>
<dd>

**min_win_rate:** `Option<f64>` 
    
</dd>
</dl>

<dl>
<dd>

**max_win_rate:** `Option<f64>` 
    
</dd>
</dl>

<dl>
<dd>

**min_buys:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_buys:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_sells:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_sells:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_last_swap_minutes_ago:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**max_last_swap_minutes_ago:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**wallet_address:** `Option<Address>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.wallet_v2.<a href="/src/api/resources/wallet_v2/client.rs">wallet_overview</a>(chain: SupportedChainName, address: Address, time_range: Option&lt;WalletTimeRange&gt;) -> Result&lt;WalletOverviewResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .wallet_v2
        .wallet_overview(
            &SupportedChainName::Eth,
            &Address("So11111111111111111111111111111111111111112".to_string()),
            &WalletOverviewQueryRequest {
                time_range: WalletTimeRange::OneDay,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**address:** `Address` 
    
</dd>
</dl>

<dl>
<dd>

**time_range:** `WalletTimeRange` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.wallet_v2.<a href="/src/api/resources/wallet_v2/client.rs">wallet_swaps</a>(chain: SupportedChainName, address: Address, page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedWalletSwapResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .wallet_v2
        .wallet_swaps(
            &SupportedChainName::Eth,
            &Address("So11111111111111111111111111111111111111112".to_string()),
            &WalletSwapsQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**address:** `Address` 
    
</dd>
</dl>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.wallet_v2.<a href="/src/api/resources/wallet_v2/client.rs">v2wallet_tokens</a>(chain: SupportedChainName, address: Address, page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;, time_range: Option&lt;TokenTimeRange&gt;, is_active: Option&lt;Option&lt;bool&gt;&gt;) -> Result&lt;WalletTokensResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .wallet_v2
        .v2wallet_tokens(
            &SupportedChainName::Eth,
            &Address("So11111111111111111111111111111111111111112".to_string()),
            &V2WalletTokensQueryRequest {
                time_range: TokenTimeRange::OneHour,
                page: None,
                limit: None,
                is_active: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**address:** `Address` 
    
</dd>
</dl>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**time_range:** `TokenTimeRange` 
    
</dd>
</dl>

<dl>
<dd>

**is_active:** `Option<bool>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.wallet_v2.<a href="/src/api/resources/wallet_v2/client.rs">wallet_token_pnl</a>(chain: SupportedChainName, address: Address, token: Address, time_range: Option&lt;TokenTimeRange&gt;) -> Result&lt;WalletTokenPnlDetailResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .wallet_v2
        .wallet_token_pnl(
            &SupportedChainName::Eth,
            &Address("So11111111111111111111111111111111111111112".to_string()),
            &Address("So11111111111111111111111111111111111111112".to_string()),
            &WalletTokenPnlQueryRequest {
                time_range: TokenTimeRange::OneHour,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**address:** `Address` 
    
</dd>
</dl>

<dl>
<dd>

**token:** `Address` 
    
</dd>
</dl>

<dl>
<dd>

**time_range:** `TokenTimeRange` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.wallet_v2.<a href="/src/api/resources/wallet_v2/client.rs">wallet_token_swaps</a>(chain: SupportedChainName, address: Address, token: Address, page: Option&lt;Option&lt;i64&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;) -> Result&lt;PaginatedTokenSwapResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .wallet_v2
        .wallet_token_swaps(
            &SupportedChainName::Eth,
            &Address("So11111111111111111111111111111111111111112".to_string()),
            &Address("So11111111111111111111111111111111111111112".to_string()),
            &WalletTokenSwapsQueryRequest {
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**chain:** `SupportedChainName` 
    
</dd>
</dl>

<dl>
<dd>

**address:** `Address` 
    
</dd>
</dl>

<dl>
<dd>

**token:** `Address` 
    
</dd>
</dl>

<dl>
<dd>

**page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## Watchlist v2
<details><summary><code>client.watchlist_v2.<a href="/src/api/resources/watchlist_v2/client.rs">watchlist_get_builtin_calls</a>(caller_id: Option&lt;Option&lt;String&gt;&gt;, min_price: Option&lt;Option&lt;StringEncodedDecimal&gt;&gt;, max_price: Option&lt;Option&lt;StringEncodedDecimal&gt;&gt;, min_multiplier: Option&lt;Option&lt;StringEncodedDecimal&gt;&gt;, max_multiplier: Option&lt;Option&lt;StringEncodedDecimal&gt;&gt;, min_marketcap: Option&lt;Option&lt;StringEncodedDecimal&gt;&gt;, max_marketcap: Option&lt;Option&lt;StringEncodedDecimal&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;, cursor_timestamp: Option&lt;Option&lt;String&gt;&gt;, swap_type: Option&lt;Option&lt;SwapType&gt;&gt;) -> Result&lt;WatchlistCallResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .watchlist_v2
        .watchlist_get_builtin_calls(
            &WatchlistGetBuiltinCallsQueryRequest {
                min_price: Some(StringEncodedDecimal("1234567890.123456789".to_string())),
                max_price: Some(StringEncodedDecimal("1234567890.123456789".to_string())),
                min_multiplier: Some(StringEncodedDecimal("1234567890.123456789".to_string())),
                max_multiplier: Some(StringEncodedDecimal("1234567890.123456789".to_string())),
                min_marketcap: Some(StringEncodedDecimal("1234567890.123456789".to_string())),
                max_marketcap: Some(StringEncodedDecimal("1234567890.123456789".to_string())),
                caller_id: None,
                chains: vec![],
                limit: None,
                cursor_timestamp: None,
                swap_type: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**caller_id:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price:** `Option<StringEncodedDecimal>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price:** `Option<StringEncodedDecimal>` 
    
</dd>
</dl>

<dl>
<dd>

**min_multiplier:** `Option<StringEncodedDecimal>` 
    
</dd>
</dl>

<dl>
<dd>

**max_multiplier:** `Option<StringEncodedDecimal>` 
    
</dd>
</dl>

<dl>
<dd>

**min_marketcap:** `Option<StringEncodedDecimal>` 
    
</dd>
</dl>

<dl>
<dd>

**max_marketcap:** `Option<StringEncodedDecimal>` 
    
</dd>
</dl>

<dl>
<dd>

**chains:** `Option<SupportedChainName>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**cursor_timestamp:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**swap_type:** `Option<SwapType>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.watchlist_v2.<a href="/src/api/resources/watchlist_v2/client.rs">watchlist_get_calls</a>(watchlist_type: WatchlistType, caller_id: Option&lt;Option&lt;String&gt;&gt;, min_price: Option&lt;Option&lt;StringEncodedDecimal&gt;&gt;, max_price: Option&lt;Option&lt;StringEncodedDecimal&gt;&gt;, min_multiplier: Option&lt;Option&lt;StringEncodedDecimal&gt;&gt;, max_multiplier: Option&lt;Option&lt;StringEncodedDecimal&gt;&gt;, min_marketcap: Option&lt;Option&lt;StringEncodedDecimal&gt;&gt;, max_marketcap: Option&lt;Option&lt;StringEncodedDecimal&gt;&gt;, limit: Option&lt;Option&lt;i64&gt;&gt;, cursor_timestamp: Option&lt;Option&lt;String&gt;&gt;, swap_type: Option&lt;Option&lt;SwapType&gt;&gt;) -> Result&lt;WatchlistCallResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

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
        .watchlist_v2
        .watchlist_get_calls(
            &WatchlistType::TelegramConnection,
            &WatchlistGetCallsQueryRequest {
                min_price: Some(StringEncodedDecimal("1234567890.123456789".to_string())),
                max_price: Some(StringEncodedDecimal("1234567890.123456789".to_string())),
                min_multiplier: Some(StringEncodedDecimal("1234567890.123456789".to_string())),
                max_multiplier: Some(StringEncodedDecimal("1234567890.123456789".to_string())),
                min_marketcap: Some(StringEncodedDecimal("1234567890.123456789".to_string())),
                max_marketcap: Some(StringEncodedDecimal("1234567890.123456789".to_string())),
                caller_id: None,
                chains: vec![],
                limit: None,
                cursor_timestamp: None,
                swap_type: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**watchlist_type:** `WatchlistType` — Source type to filter by
    
</dd>
</dl>

<dl>
<dd>

**caller_id:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price:** `Option<StringEncodedDecimal>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price:** `Option<StringEncodedDecimal>` 
    
</dd>
</dl>

<dl>
<dd>

**min_multiplier:** `Option<StringEncodedDecimal>` 
    
</dd>
</dl>

<dl>
<dd>

**max_multiplier:** `Option<StringEncodedDecimal>` 
    
</dd>
</dl>

<dl>
<dd>

**min_marketcap:** `Option<StringEncodedDecimal>` 
    
</dd>
</dl>

<dl>
<dd>

**max_marketcap:** `Option<StringEncodedDecimal>` 
    
</dd>
</dl>

<dl>
<dd>

**chains:** `Option<SupportedChainName>` 
    
</dd>
</dl>

<dl>
<dd>

**limit:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**cursor_timestamp:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**swap_type:** `Option<SwapType>` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

