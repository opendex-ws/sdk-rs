pub use crate::prelude::*;

/// A token swap record with event-time swap details and the token’s current price and market capitalization in USD and the chain’s native or quote-token currency. It may also include current profit or loss for qualifying BUY swaps.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TraderTokenSwapEntry {
    #[serde(flatten)]
    pub token_swap_record_fields: TokenSwapRecord,
    /// Current market capitalization of the token.
    #[serde(rename = "currentMarketCapNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub current_market_cap_native: f64,
    /// Exact decimal string for `currentMarketCapNative`.
    #[serde(rename = "currentMarketCapNativeStr")]
    pub current_market_cap_native_str: String,
    /// Current market capitalization of the token in US dollars.
    #[serde(rename = "currentMarketCapUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub current_market_cap_usd: f64,
    /// Exact decimal string for `currentMarketCapUsd`.
    #[serde(rename = "currentMarketCapUsdStr")]
    pub current_market_cap_usd_str: String,
    /// Current token price.
    #[serde(rename = "currentPriceNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub current_price_native: f64,
    /// Exact decimal string for `currentPriceNative`.
    #[serde(rename = "currentPriceNativeStr")]
    pub current_price_native_str: String,
    /// Current token price in US dollars.
    #[serde(rename = "currentPriceUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub current_price_usd: f64,
    /// Exact decimal string for `currentPriceUsd`.
    #[serde(rename = "currentPriceUsdStr")]
    pub current_price_usd_str: String,
    /// Current profit or loss on a `BUY` swap. Omitted for sells and when the token has no positive price.
    #[serde(rename = "profitNative")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub profit_native: Option<f64>,
    /// Exact decimal string for `profitNative`.
    #[serde(rename = "profitNativeStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profit_native_str: Option<String>,
    /// Current profit or loss on a `BUY` swap, in USD. Omitted for sells and when the token has no positive price.
    #[serde(rename = "profitUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub profit_usd: Option<f64>,
    /// Exact decimal string for `profitUsd`.
    #[serde(rename = "profitUsdStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profit_usd_str: Option<String>,
}

impl TraderTokenSwapEntry {
    pub fn builder() -> TraderTokenSwapEntryBuilder {
        <TraderTokenSwapEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderTokenSwapEntryBuilder {
    token_swap_record_fields: Option<TokenSwapRecord>,
    current_market_cap_native: Option<f64>,
    current_market_cap_native_str: Option<String>,
    current_market_cap_usd: Option<f64>,
    current_market_cap_usd_str: Option<String>,
    current_price_native: Option<f64>,
    current_price_native_str: Option<String>,
    current_price_usd: Option<f64>,
    current_price_usd_str: Option<String>,
    profit_native: Option<f64>,
    profit_native_str: Option<String>,
    profit_usd: Option<f64>,
    profit_usd_str: Option<String>,
}

impl TraderTokenSwapEntryBuilder {
    pub fn token_swap_record_fields(mut self, value: TokenSwapRecord) -> Self {
        self.token_swap_record_fields = Some(value);
        self
    }

    pub fn current_market_cap_native(mut self, value: f64) -> Self {
        self.current_market_cap_native = Some(value);
        self
    }

    pub fn current_market_cap_native_str(mut self, value: impl Into<String>) -> Self {
        self.current_market_cap_native_str = Some(value.into());
        self
    }

    pub fn current_market_cap_usd(mut self, value: f64) -> Self {
        self.current_market_cap_usd = Some(value);
        self
    }

    pub fn current_market_cap_usd_str(mut self, value: impl Into<String>) -> Self {
        self.current_market_cap_usd_str = Some(value.into());
        self
    }

    pub fn current_price_native(mut self, value: f64) -> Self {
        self.current_price_native = Some(value);
        self
    }

    pub fn current_price_native_str(mut self, value: impl Into<String>) -> Self {
        self.current_price_native_str = Some(value.into());
        self
    }

    pub fn current_price_usd(mut self, value: f64) -> Self {
        self.current_price_usd = Some(value);
        self
    }

    pub fn current_price_usd_str(mut self, value: impl Into<String>) -> Self {
        self.current_price_usd_str = Some(value.into());
        self
    }

    pub fn profit_native(mut self, value: f64) -> Self {
        self.profit_native = Some(value);
        self
    }

    pub fn profit_native_str(mut self, value: impl Into<String>) -> Self {
        self.profit_native_str = Some(value.into());
        self
    }

    pub fn profit_usd(mut self, value: f64) -> Self {
        self.profit_usd = Some(value);
        self
    }

    pub fn profit_usd_str(mut self, value: impl Into<String>) -> Self {
        self.profit_usd_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TraderTokenSwapEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_swap_record_fields`](TraderTokenSwapEntryBuilder::token_swap_record_fields)
    /// - [`current_market_cap_native`](TraderTokenSwapEntryBuilder::current_market_cap_native)
    /// - [`current_market_cap_native_str`](TraderTokenSwapEntryBuilder::current_market_cap_native_str)
    /// - [`current_market_cap_usd`](TraderTokenSwapEntryBuilder::current_market_cap_usd)
    /// - [`current_market_cap_usd_str`](TraderTokenSwapEntryBuilder::current_market_cap_usd_str)
    /// - [`current_price_native`](TraderTokenSwapEntryBuilder::current_price_native)
    /// - [`current_price_native_str`](TraderTokenSwapEntryBuilder::current_price_native_str)
    /// - [`current_price_usd`](TraderTokenSwapEntryBuilder::current_price_usd)
    /// - [`current_price_usd_str`](TraderTokenSwapEntryBuilder::current_price_usd_str)
    pub fn build(self) -> Result<TraderTokenSwapEntry, BuildError> {
        Ok(TraderTokenSwapEntry {
            token_swap_record_fields: self
                .token_swap_record_fields
                .ok_or_else(|| BuildError::missing_field("token_swap_record_fields"))?,
            current_market_cap_native: self
                .current_market_cap_native
                .ok_or_else(|| BuildError::missing_field("current_market_cap_native"))?,
            current_market_cap_native_str: self
                .current_market_cap_native_str
                .ok_or_else(|| BuildError::missing_field("current_market_cap_native_str"))?,
            current_market_cap_usd: self
                .current_market_cap_usd
                .ok_or_else(|| BuildError::missing_field("current_market_cap_usd"))?,
            current_market_cap_usd_str: self
                .current_market_cap_usd_str
                .ok_or_else(|| BuildError::missing_field("current_market_cap_usd_str"))?,
            current_price_native: self
                .current_price_native
                .ok_or_else(|| BuildError::missing_field("current_price_native"))?,
            current_price_native_str: self
                .current_price_native_str
                .ok_or_else(|| BuildError::missing_field("current_price_native_str"))?,
            current_price_usd: self
                .current_price_usd
                .ok_or_else(|| BuildError::missing_field("current_price_usd"))?,
            current_price_usd_str: self
                .current_price_usd_str
                .ok_or_else(|| BuildError::missing_field("current_price_usd_str"))?,
            profit_native: self.profit_native,
            profit_native_str: self.profit_native_str,
            profit_usd: self.profit_usd,
            profit_usd_str: self.profit_usd_str,
        })
    }
}
