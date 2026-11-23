pub use crate::prelude::*;

/// Current and baseline token valuation and liquidity, fully diluted value, total supply, and base- and quote-token reserves. USD and quote-token amounts are provided as numeric values with exact decimal string companions.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenMarketQuote {
    #[serde(flatten)]
    pub token_market_valuation_fields: TokenMarketValuation,
    /// Fully diluted valuation in USD, meaning total supply priced at the current price.
    #[serde(rename = "fullyDilutedValue")]
    #[serde(with = "crate::core::number_serializers")]
    pub fully_diluted_value: f64,
    /// Exact decimal string for `fullyDilutedValue`.
    #[serde(rename = "fullyDilutedValueStr")]
    pub fully_diluted_value_str: String,
    /// Change in liquidity since `liquidityInitialUsd`. Reports 0 when there is no usable baseline, which is not the same as no change.
    #[serde(rename = "liquidityChangePct")]
    #[serde(with = "crate::core::number_serializers")]
    pub liquidity_change_pct: f64,
    /// Initial baseline liquidity in the pair’s quote token, expressed in display units.
    #[serde(rename = "liquidityInitialNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub liquidity_initial_native: f64,
    /// Exact decimal string for `liquidityInitialNative`.
    #[serde(rename = "liquidityInitialNativeStr")]
    pub liquidity_initial_native_str: String,
    /// Initial baseline liquidity in USD.
    #[serde(rename = "liquidityInitialUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub liquidity_initial_usd: f64,
    /// Exact decimal string for `liquidityInitialUsd`.
    #[serde(rename = "liquidityInitialUsdStr")]
    pub liquidity_initial_usd_str: String,
    /// Current liquidity in the pair’s quote token, expressed in display units.
    #[serde(rename = "liquidityNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub liquidity_native: f64,
    /// Exact decimal string for `liquidityNative`.
    #[serde(rename = "liquidityNativeStr")]
    pub liquidity_native_str: String,
    /// Current liquidity in USD.
    #[serde(rename = "liquidityUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub liquidity_usd: f64,
    /// Exact decimal string for `liquidityUsd`.
    #[serde(rename = "liquidityUsdStr")]
    pub liquidity_usd_str: String,
    /// Change in market cap since `marketCapInitialUsd`. Reports 0 when there is no usable baseline, which is not the same as no change.
    #[serde(rename = "marketCapChangePct")]
    #[serde(with = "crate::core::number_serializers")]
    pub market_cap_change_pct: f64,
    /// Initial market capitalization.
    #[serde(rename = "marketCapInitialNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub market_cap_initial_native: f64,
    /// Exact decimal string for `marketCapInitialNative`.
    #[serde(rename = "marketCapInitialNativeStr")]
    pub market_cap_initial_native_str: String,
    /// Initial market capitalization in USD, used as the baseline for market-cap change.
    #[serde(rename = "marketCapInitialUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub market_cap_initial_usd: f64,
    /// Exact decimal string for `marketCapInitialUsd`.
    #[serde(rename = "marketCapInitialUsdStr")]
    pub market_cap_initial_usd_str: String,
    /// Quote-token reserve held in the pool.
    #[serde(rename = "pooledQuoteToken")]
    #[serde(with = "crate::core::number_serializers")]
    pub pooled_quote_token: f64,
    /// Exact decimal string for `pooledQuoteToken`.
    #[serde(rename = "pooledQuoteTokenStr")]
    pub pooled_quote_token_str: String,
    /// Base-token reserve held in the pool.
    #[serde(rename = "pooledToken")]
    #[serde(with = "crate::core::number_serializers")]
    pub pooled_token: f64,
    /// Exact decimal string for `pooledToken`.
    #[serde(rename = "pooledTokenStr")]
    pub pooled_token_str: String,
    /// Total supply of the base token. Use `totalSupplyStr` for large supplies, which lose precision as a number.
    #[serde(rename = "totalSupply")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_supply: f64,
    /// Exact decimal string for `totalSupply`.
    #[serde(rename = "totalSupplyStr")]
    pub total_supply_str: String,
}

impl TokenMarketQuote {
    pub fn builder() -> TokenMarketQuoteBuilder {
        <TokenMarketQuoteBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketQuoteBuilder {
    token_market_valuation_fields: Option<TokenMarketValuation>,
    fully_diluted_value: Option<f64>,
    fully_diluted_value_str: Option<String>,
    liquidity_change_pct: Option<f64>,
    liquidity_initial_native: Option<f64>,
    liquidity_initial_native_str: Option<String>,
    liquidity_initial_usd: Option<f64>,
    liquidity_initial_usd_str: Option<String>,
    liquidity_native: Option<f64>,
    liquidity_native_str: Option<String>,
    liquidity_usd: Option<f64>,
    liquidity_usd_str: Option<String>,
    market_cap_change_pct: Option<f64>,
    market_cap_initial_native: Option<f64>,
    market_cap_initial_native_str: Option<String>,
    market_cap_initial_usd: Option<f64>,
    market_cap_initial_usd_str: Option<String>,
    pooled_quote_token: Option<f64>,
    pooled_quote_token_str: Option<String>,
    pooled_token: Option<f64>,
    pooled_token_str: Option<String>,
    total_supply: Option<f64>,
    total_supply_str: Option<String>,
}

impl TokenMarketQuoteBuilder {
    pub fn token_market_valuation_fields(mut self, value: TokenMarketValuation) -> Self {
        self.token_market_valuation_fields = Some(value);
        self
    }

    pub fn fully_diluted_value(mut self, value: f64) -> Self {
        self.fully_diluted_value = Some(value);
        self
    }

    pub fn fully_diluted_value_str(mut self, value: impl Into<String>) -> Self {
        self.fully_diluted_value_str = Some(value.into());
        self
    }

    pub fn liquidity_change_pct(mut self, value: f64) -> Self {
        self.liquidity_change_pct = Some(value);
        self
    }

    pub fn liquidity_initial_native(mut self, value: f64) -> Self {
        self.liquidity_initial_native = Some(value);
        self
    }

    pub fn liquidity_initial_native_str(mut self, value: impl Into<String>) -> Self {
        self.liquidity_initial_native_str = Some(value.into());
        self
    }

    pub fn liquidity_initial_usd(mut self, value: f64) -> Self {
        self.liquidity_initial_usd = Some(value);
        self
    }

    pub fn liquidity_initial_usd_str(mut self, value: impl Into<String>) -> Self {
        self.liquidity_initial_usd_str = Some(value.into());
        self
    }

    pub fn liquidity_native(mut self, value: f64) -> Self {
        self.liquidity_native = Some(value);
        self
    }

    pub fn liquidity_native_str(mut self, value: impl Into<String>) -> Self {
        self.liquidity_native_str = Some(value.into());
        self
    }

    pub fn liquidity_usd(mut self, value: f64) -> Self {
        self.liquidity_usd = Some(value);
        self
    }

    pub fn liquidity_usd_str(mut self, value: impl Into<String>) -> Self {
        self.liquidity_usd_str = Some(value.into());
        self
    }

    pub fn market_cap_change_pct(mut self, value: f64) -> Self {
        self.market_cap_change_pct = Some(value);
        self
    }

    pub fn market_cap_initial_native(mut self, value: f64) -> Self {
        self.market_cap_initial_native = Some(value);
        self
    }

    pub fn market_cap_initial_native_str(mut self, value: impl Into<String>) -> Self {
        self.market_cap_initial_native_str = Some(value.into());
        self
    }

    pub fn market_cap_initial_usd(mut self, value: f64) -> Self {
        self.market_cap_initial_usd = Some(value);
        self
    }

    pub fn market_cap_initial_usd_str(mut self, value: impl Into<String>) -> Self {
        self.market_cap_initial_usd_str = Some(value.into());
        self
    }

    pub fn pooled_quote_token(mut self, value: f64) -> Self {
        self.pooled_quote_token = Some(value);
        self
    }

    pub fn pooled_quote_token_str(mut self, value: impl Into<String>) -> Self {
        self.pooled_quote_token_str = Some(value.into());
        self
    }

    pub fn pooled_token(mut self, value: f64) -> Self {
        self.pooled_token = Some(value);
        self
    }

    pub fn pooled_token_str(mut self, value: impl Into<String>) -> Self {
        self.pooled_token_str = Some(value.into());
        self
    }

    pub fn total_supply(mut self, value: f64) -> Self {
        self.total_supply = Some(value);
        self
    }

    pub fn total_supply_str(mut self, value: impl Into<String>) -> Self {
        self.total_supply_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketQuote`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_market_valuation_fields`](TokenMarketQuoteBuilder::token_market_valuation_fields)
    /// - [`fully_diluted_value`](TokenMarketQuoteBuilder::fully_diluted_value)
    /// - [`fully_diluted_value_str`](TokenMarketQuoteBuilder::fully_diluted_value_str)
    /// - [`liquidity_change_pct`](TokenMarketQuoteBuilder::liquidity_change_pct)
    /// - [`liquidity_initial_native`](TokenMarketQuoteBuilder::liquidity_initial_native)
    /// - [`liquidity_initial_native_str`](TokenMarketQuoteBuilder::liquidity_initial_native_str)
    /// - [`liquidity_initial_usd`](TokenMarketQuoteBuilder::liquidity_initial_usd)
    /// - [`liquidity_initial_usd_str`](TokenMarketQuoteBuilder::liquidity_initial_usd_str)
    /// - [`liquidity_native`](TokenMarketQuoteBuilder::liquidity_native)
    /// - [`liquidity_native_str`](TokenMarketQuoteBuilder::liquidity_native_str)
    /// - [`liquidity_usd`](TokenMarketQuoteBuilder::liquidity_usd)
    /// - [`liquidity_usd_str`](TokenMarketQuoteBuilder::liquidity_usd_str)
    /// - [`market_cap_change_pct`](TokenMarketQuoteBuilder::market_cap_change_pct)
    /// - [`market_cap_initial_native`](TokenMarketQuoteBuilder::market_cap_initial_native)
    /// - [`market_cap_initial_native_str`](TokenMarketQuoteBuilder::market_cap_initial_native_str)
    /// - [`market_cap_initial_usd`](TokenMarketQuoteBuilder::market_cap_initial_usd)
    /// - [`market_cap_initial_usd_str`](TokenMarketQuoteBuilder::market_cap_initial_usd_str)
    /// - [`pooled_quote_token`](TokenMarketQuoteBuilder::pooled_quote_token)
    /// - [`pooled_quote_token_str`](TokenMarketQuoteBuilder::pooled_quote_token_str)
    /// - [`pooled_token`](TokenMarketQuoteBuilder::pooled_token)
    /// - [`pooled_token_str`](TokenMarketQuoteBuilder::pooled_token_str)
    /// - [`total_supply`](TokenMarketQuoteBuilder::total_supply)
    /// - [`total_supply_str`](TokenMarketQuoteBuilder::total_supply_str)
    pub fn build(self) -> Result<TokenMarketQuote, BuildError> {
        Ok(TokenMarketQuote {
            token_market_valuation_fields: self
                .token_market_valuation_fields
                .ok_or_else(|| BuildError::missing_field("token_market_valuation_fields"))?,
            fully_diluted_value: self
                .fully_diluted_value
                .ok_or_else(|| BuildError::missing_field("fully_diluted_value"))?,
            fully_diluted_value_str: self
                .fully_diluted_value_str
                .ok_or_else(|| BuildError::missing_field("fully_diluted_value_str"))?,
            liquidity_change_pct: self
                .liquidity_change_pct
                .ok_or_else(|| BuildError::missing_field("liquidity_change_pct"))?,
            liquidity_initial_native: self
                .liquidity_initial_native
                .ok_or_else(|| BuildError::missing_field("liquidity_initial_native"))?,
            liquidity_initial_native_str: self
                .liquidity_initial_native_str
                .ok_or_else(|| BuildError::missing_field("liquidity_initial_native_str"))?,
            liquidity_initial_usd: self
                .liquidity_initial_usd
                .ok_or_else(|| BuildError::missing_field("liquidity_initial_usd"))?,
            liquidity_initial_usd_str: self
                .liquidity_initial_usd_str
                .ok_or_else(|| BuildError::missing_field("liquidity_initial_usd_str"))?,
            liquidity_native: self
                .liquidity_native
                .ok_or_else(|| BuildError::missing_field("liquidity_native"))?,
            liquidity_native_str: self
                .liquidity_native_str
                .ok_or_else(|| BuildError::missing_field("liquidity_native_str"))?,
            liquidity_usd: self
                .liquidity_usd
                .ok_or_else(|| BuildError::missing_field("liquidity_usd"))?,
            liquidity_usd_str: self
                .liquidity_usd_str
                .ok_or_else(|| BuildError::missing_field("liquidity_usd_str"))?,
            market_cap_change_pct: self
                .market_cap_change_pct
                .ok_or_else(|| BuildError::missing_field("market_cap_change_pct"))?,
            market_cap_initial_native: self
                .market_cap_initial_native
                .ok_or_else(|| BuildError::missing_field("market_cap_initial_native"))?,
            market_cap_initial_native_str: self
                .market_cap_initial_native_str
                .ok_or_else(|| BuildError::missing_field("market_cap_initial_native_str"))?,
            market_cap_initial_usd: self
                .market_cap_initial_usd
                .ok_or_else(|| BuildError::missing_field("market_cap_initial_usd"))?,
            market_cap_initial_usd_str: self
                .market_cap_initial_usd_str
                .ok_or_else(|| BuildError::missing_field("market_cap_initial_usd_str"))?,
            pooled_quote_token: self
                .pooled_quote_token
                .ok_or_else(|| BuildError::missing_field("pooled_quote_token"))?,
            pooled_quote_token_str: self
                .pooled_quote_token_str
                .ok_or_else(|| BuildError::missing_field("pooled_quote_token_str"))?,
            pooled_token: self
                .pooled_token
                .ok_or_else(|| BuildError::missing_field("pooled_token"))?,
            pooled_token_str: self
                .pooled_token_str
                .ok_or_else(|| BuildError::missing_field("pooled_token_str"))?,
            total_supply: self
                .total_supply
                .ok_or_else(|| BuildError::missing_field("total_supply"))?,
            total_supply_str: self
                .total_supply_str
                .ok_or_else(|| BuildError::missing_field("total_supply_str"))?,
        })
    }
}
