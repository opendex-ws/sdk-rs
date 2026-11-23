pub use crate::prelude::*;

/// Token amount, swap-time token price, and swap-time market capitalization for the associated token, each expressed in USD and native or quote-token units. Numeric fields are convenient numeric values; corresponding `Str` fields preserve the exact decimal values.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenSwapValue {
    /// Value of the swap, in native currency.
    #[serde(rename = "amountNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub amount_native: f64,
    /// Exact decimal string for `amountNative`.
    #[serde(rename = "amountNativeStr")]
    pub amount_native_str: String,
    /// Number of tokens exchanged.
    #[serde(rename = "amountToken")]
    #[serde(with = "crate::core::number_serializers")]
    pub amount_token: f64,
    /// Exact decimal string for `amountToken`.
    #[serde(rename = "amountTokenStr")]
    pub amount_token_str: String,
    /// Value of the swap, in USD.
    #[serde(rename = "amountUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub amount_usd: f64,
    /// Exact decimal string for `amountUsd`.
    #[serde(rename = "amountUsdStr")]
    pub amount_usd_str: String,
    /// Market capitalization at the time of the swap.
    #[serde(rename = "marketCapNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub market_cap_native: f64,
    /// Exact decimal string for `marketCapNative`.
    #[serde(rename = "marketCapNativeStr")]
    pub market_cap_native_str: String,
    /// Market capitalization at the time of the swap, in USD, not now.
    #[serde(rename = "marketCapUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub market_cap_usd: f64,
    /// Exact decimal string for `marketCapUsd`.
    #[serde(rename = "marketCapUsdStr")]
    pub market_cap_usd_str: String,
    /// Price per token at the time of the swap.
    #[serde(rename = "priceNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub price_native: f64,
    /// Exact decimal string for `priceNative`.
    #[serde(rename = "priceNativeStr")]
    pub price_native_str: String,
    /// Price per token at the time of the swap, in USD.
    #[serde(rename = "priceUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub price_usd: f64,
    /// Exact decimal string for `priceUsd`.
    #[serde(rename = "priceUsdStr")]
    pub price_usd_str: String,
    /// Identity and total supply of the swapped token.
    pub token: TokenSwapTokenDetail,
}

impl TokenSwapValue {
    pub fn builder() -> TokenSwapValueBuilder {
        <TokenSwapValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSwapValueBuilder {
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
    token: Option<TokenSwapTokenDetail>,
}

impl TokenSwapValueBuilder {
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

    pub fn token(mut self, value: TokenSwapTokenDetail) -> Self {
        self.token = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenSwapValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_native`](TokenSwapValueBuilder::amount_native)
    /// - [`amount_native_str`](TokenSwapValueBuilder::amount_native_str)
    /// - [`amount_token`](TokenSwapValueBuilder::amount_token)
    /// - [`amount_token_str`](TokenSwapValueBuilder::amount_token_str)
    /// - [`amount_usd`](TokenSwapValueBuilder::amount_usd)
    /// - [`amount_usd_str`](TokenSwapValueBuilder::amount_usd_str)
    /// - [`market_cap_native`](TokenSwapValueBuilder::market_cap_native)
    /// - [`market_cap_native_str`](TokenSwapValueBuilder::market_cap_native_str)
    /// - [`market_cap_usd`](TokenSwapValueBuilder::market_cap_usd)
    /// - [`market_cap_usd_str`](TokenSwapValueBuilder::market_cap_usd_str)
    /// - [`price_native`](TokenSwapValueBuilder::price_native)
    /// - [`price_native_str`](TokenSwapValueBuilder::price_native_str)
    /// - [`price_usd`](TokenSwapValueBuilder::price_usd)
    /// - [`price_usd_str`](TokenSwapValueBuilder::price_usd_str)
    /// - [`token`](TokenSwapValueBuilder::token)
    pub fn build(self) -> Result<TokenSwapValue, BuildError> {
        Ok(TokenSwapValue {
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
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
        })
    }
}
