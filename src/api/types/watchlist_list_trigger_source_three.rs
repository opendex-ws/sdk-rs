pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WatchlistListTriggerSourceThree {
    #[serde(flatten)]
    pub wallet_source_identity_fields: WalletSourceIdentity,
    /// Identifies this as a wallet source; always `WALLET` in this variant.
    pub r#type: WatchlistListTriggerSourceThreeType,
    /// Non-negative elapsed age of the wallet transaction in whole seconds at response time. Future-dated timestamps are reported as `0`.
    #[serde(rename = "ageSeconds")]
    pub age_seconds: i64,
    /// Swap notional in the chain’s native or quote-token unit. The numeric value is shown to two decimal places; use `amountNativeStr` for the exact unrounded decimal value.
    #[serde(rename = "amountNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub amount_native: f64,
    /// Exact decimal string for the traded token amount in the chain’s native or quote-token unit. Use this field when numeric precision must be preserved.
    #[serde(rename = "amountNativeStr")]
    pub amount_native_str: String,
    /// Quantity of the traded token in token units. The numeric value is shown to two decimal places; use `amountTokenStr` for the exact unrounded decimal quantity.
    #[serde(rename = "amountToken")]
    #[serde(with = "crate::core::number_serializers")]
    pub amount_token: f64,
    /// Exact, unrounded decimal string for the traded token quantity. Use this field when exact precision must be preserved.
    #[serde(rename = "amountTokenStr")]
    pub amount_token_str: String,
    /// USD-denominated notional of the token amount traded in the wallet-triggered swap. The numeric value uses four decimal places for display; use `amountUsdStr` for the exact decimal representation.
    #[serde(rename = "amountUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub amount_usd: f64,
    /// Exact decimal representation of the wallet transaction’s USD-denominated token amount. Use this field to preserve or display the value without numeric rounding.
    #[serde(rename = "amountUsdStr")]
    pub amount_usd_str: String,
    /// Token market capitalization at the wallet-triggered swap event, expressed in the chain's native or quote-token currency. The numeric value uses two decimal places for display; use `marketCapNativeStr` for the exact decimal representation.
    #[serde(rename = "marketCapNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub market_cap_native: f64,
    /// Exact decimal representation of the token market capitalization at the wallet transaction, in the chain’s native or quote-token currency. Use this field to preserve or display the value without numeric rounding.
    #[serde(rename = "marketCapNativeStr")]
    pub market_cap_native_str: String,
    /// Token market capitalization in USD at the time of the wallet transaction. Use `marketCapUsdStr` for the exact decimal representation.
    #[serde(rename = "marketCapUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub market_cap_usd: f64,
    /// Exact decimal representation of the token market capitalization at the wallet transaction, in USD. Use this field to preserve or display the value without numeric rounding.
    #[serde(rename = "marketCapUsdStr")]
    pub market_cap_usd_str: String,
    /// Price of one traded token at the swap event, in the chain's native or quote-token currency; `priceNativeStr` carries the exact decimal. Returns 0 when the recorded token amount is zero or negative.
    #[serde(rename = "priceNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub price_native: f64,
    /// Exact decimal representation of the token price at the wallet transaction, in the chain’s native or quote-token currency. Use this field to preserve or display the value without numeric rounding.
    #[serde(rename = "priceNativeStr")]
    pub price_native_str: String,
    /// Price of one token in USD at the wallet-triggered swap. The numeric value is provided for display; use `priceUsdStr` for the exact decimal representation.
    #[serde(rename = "priceUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub price_usd: f64,
    /// Exact decimal representation of the token price at the wallet transaction, in USD. Use this field to preserve or display the value without numeric rounding.
    #[serde(rename = "priceUsdStr")]
    pub price_usd_str: String,
    /// Direction of the wallet swap: `BUY` indicates a purchase and `SELL` indicates a sale.
    pub side: WatchlistListTriggerSourceThreeSide,
    /// Wallet transaction time as a Unix epoch milliseconds.
    pub timestamp: i64,
    /// ISO 8601 representation of the wallet transaction time, corresponding to timestamp in Unix epoch milliseconds.
    #[serde(rename = "timestampStr")]
    pub timestamp_str: String,
    /// Details of the token involved in the wallet swap event.
    pub token: TokenSwapTokenDetail,
}

impl WatchlistListTriggerSourceThree {
    pub fn builder() -> WatchlistListTriggerSourceThreeBuilder {
        <WatchlistListTriggerSourceThreeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistListTriggerSourceThreeBuilder {
    wallet_source_identity_fields: Option<WalletSourceIdentity>,
    r#type: Option<WatchlistListTriggerSourceThreeType>,
    age_seconds: Option<i64>,
    amount_native: Option<f64>,
    amount_native_str: Option<String>,
    amount_token: Option<f64>,
    amount_token_str: Option<String>,
    amount_usd: Option<f64>,
    amount_usd_str: Option<String>,
    market_cap_native: Option<f64>,
    market_cap_native_str: Option<String>,
    market_cap_usd: Option<f64>,
    market_cap_usd_str: Option<String>,
    price_native: Option<f64>,
    price_native_str: Option<String>,
    price_usd: Option<f64>,
    price_usd_str: Option<String>,
    side: Option<WatchlistListTriggerSourceThreeSide>,
    timestamp: Option<i64>,
    timestamp_str: Option<String>,
    token: Option<TokenSwapTokenDetail>,
}

impl WatchlistListTriggerSourceThreeBuilder {
    pub fn wallet_source_identity_fields(mut self, value: WalletSourceIdentity) -> Self {
        self.wallet_source_identity_fields = Some(value);
        self
    }

    pub fn r#type(mut self, value: WatchlistListTriggerSourceThreeType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn age_seconds(mut self, value: i64) -> Self {
        self.age_seconds = Some(value);
        self
    }

    pub fn amount_native(mut self, value: f64) -> Self {
        self.amount_native = Some(value);
        self
    }

    pub fn amount_native_str(mut self, value: impl Into<String>) -> Self {
        self.amount_native_str = Some(value.into());
        self
    }

    pub fn amount_token(mut self, value: f64) -> Self {
        self.amount_token = Some(value);
        self
    }

    pub fn amount_token_str(mut self, value: impl Into<String>) -> Self {
        self.amount_token_str = Some(value.into());
        self
    }

    pub fn amount_usd(mut self, value: f64) -> Self {
        self.amount_usd = Some(value);
        self
    }

    pub fn amount_usd_str(mut self, value: impl Into<String>) -> Self {
        self.amount_usd_str = Some(value.into());
        self
    }

    pub fn market_cap_native(mut self, value: f64) -> Self {
        self.market_cap_native = Some(value);
        self
    }

    pub fn market_cap_native_str(mut self, value: impl Into<String>) -> Self {
        self.market_cap_native_str = Some(value.into());
        self
    }

    pub fn market_cap_usd(mut self, value: f64) -> Self {
        self.market_cap_usd = Some(value);
        self
    }

    pub fn market_cap_usd_str(mut self, value: impl Into<String>) -> Self {
        self.market_cap_usd_str = Some(value.into());
        self
    }

    pub fn price_native(mut self, value: f64) -> Self {
        self.price_native = Some(value);
        self
    }

    pub fn price_native_str(mut self, value: impl Into<String>) -> Self {
        self.price_native_str = Some(value.into());
        self
    }

    pub fn price_usd(mut self, value: f64) -> Self {
        self.price_usd = Some(value);
        self
    }

    pub fn price_usd_str(mut self, value: impl Into<String>) -> Self {
        self.price_usd_str = Some(value.into());
        self
    }

    pub fn side(mut self, value: WatchlistListTriggerSourceThreeSide) -> Self {
        self.side = Some(value);
        self
    }

    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.timestamp_str = Some(value.into());
        self
    }

    pub fn token(mut self, value: TokenSwapTokenDetail) -> Self {
        self.token = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistListTriggerSourceThree`].
    /// This method will fail if any of the following fields are not set:
    /// - [`wallet_source_identity_fields`](WatchlistListTriggerSourceThreeBuilder::wallet_source_identity_fields)
    /// - [`r#type`](WatchlistListTriggerSourceThreeBuilder::r#type)
    /// - [`age_seconds`](WatchlistListTriggerSourceThreeBuilder::age_seconds)
    /// - [`amount_native`](WatchlistListTriggerSourceThreeBuilder::amount_native)
    /// - [`amount_native_str`](WatchlistListTriggerSourceThreeBuilder::amount_native_str)
    /// - [`amount_token`](WatchlistListTriggerSourceThreeBuilder::amount_token)
    /// - [`amount_token_str`](WatchlistListTriggerSourceThreeBuilder::amount_token_str)
    /// - [`amount_usd`](WatchlistListTriggerSourceThreeBuilder::amount_usd)
    /// - [`amount_usd_str`](WatchlistListTriggerSourceThreeBuilder::amount_usd_str)
    /// - [`market_cap_native`](WatchlistListTriggerSourceThreeBuilder::market_cap_native)
    /// - [`market_cap_native_str`](WatchlistListTriggerSourceThreeBuilder::market_cap_native_str)
    /// - [`market_cap_usd`](WatchlistListTriggerSourceThreeBuilder::market_cap_usd)
    /// - [`market_cap_usd_str`](WatchlistListTriggerSourceThreeBuilder::market_cap_usd_str)
    /// - [`price_native`](WatchlistListTriggerSourceThreeBuilder::price_native)
    /// - [`price_native_str`](WatchlistListTriggerSourceThreeBuilder::price_native_str)
    /// - [`price_usd`](WatchlistListTriggerSourceThreeBuilder::price_usd)
    /// - [`price_usd_str`](WatchlistListTriggerSourceThreeBuilder::price_usd_str)
    /// - [`side`](WatchlistListTriggerSourceThreeBuilder::side)
    /// - [`timestamp`](WatchlistListTriggerSourceThreeBuilder::timestamp)
    /// - [`timestamp_str`](WatchlistListTriggerSourceThreeBuilder::timestamp_str)
    /// - [`token`](WatchlistListTriggerSourceThreeBuilder::token)
    pub fn build(self) -> Result<WatchlistListTriggerSourceThree, BuildError> {
        Ok(WatchlistListTriggerSourceThree {
            wallet_source_identity_fields: self
                .wallet_source_identity_fields
                .ok_or_else(|| BuildError::missing_field("wallet_source_identity_fields"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            age_seconds: self
                .age_seconds
                .ok_or_else(|| BuildError::missing_field("age_seconds"))?,
            amount_native: self
                .amount_native
                .ok_or_else(|| BuildError::missing_field("amount_native"))?,
            amount_native_str: self
                .amount_native_str
                .ok_or_else(|| BuildError::missing_field("amount_native_str"))?,
            amount_token: self
                .amount_token
                .ok_or_else(|| BuildError::missing_field("amount_token"))?,
            amount_token_str: self
                .amount_token_str
                .ok_or_else(|| BuildError::missing_field("amount_token_str"))?,
            amount_usd: self
                .amount_usd
                .ok_or_else(|| BuildError::missing_field("amount_usd"))?,
            amount_usd_str: self
                .amount_usd_str
                .ok_or_else(|| BuildError::missing_field("amount_usd_str"))?,
            market_cap_native: self
                .market_cap_native
                .ok_or_else(|| BuildError::missing_field("market_cap_native"))?,
            market_cap_native_str: self
                .market_cap_native_str
                .ok_or_else(|| BuildError::missing_field("market_cap_native_str"))?,
            market_cap_usd: self
                .market_cap_usd
                .ok_or_else(|| BuildError::missing_field("market_cap_usd"))?,
            market_cap_usd_str: self
                .market_cap_usd_str
                .ok_or_else(|| BuildError::missing_field("market_cap_usd_str"))?,
            price_native: self
                .price_native
                .ok_or_else(|| BuildError::missing_field("price_native"))?,
            price_native_str: self
                .price_native_str
                .ok_or_else(|| BuildError::missing_field("price_native_str"))?,
            price_usd: self
                .price_usd
                .ok_or_else(|| BuildError::missing_field("price_usd"))?,
            price_usd_str: self
                .price_usd_str
                .ok_or_else(|| BuildError::missing_field("price_usd_str"))?,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            timestamp_str: self
                .timestamp_str
                .ok_or_else(|| BuildError::missing_field("timestamp_str"))?,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
        })
    }
}
