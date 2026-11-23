pub use crate::prelude::*;

/// Live update containing the current aggregated candle for a token pair, along with its chain, addresses, timeframe, measurement mode, pagination flag, and display-format metadata.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenCandleUpdate {
    /// Candle records, each with OHLC values, USD volume, and the candle-open time.
    pub candles: Vec<CandleItem>,
    /// Chain containing the token and pair.
    pub chain: TokenCandleUpdateChain,
    /// Always `false` on live updates, which carry only the current candle.
    #[serde(rename = "hasMore")]
    pub has_more: bool,
    /// Measurement represented by each candle: `price` for token price values or `marketCap` for token market-capitalization values.
    pub mode: TokenCandleUpdateMode,
    /// Address of the pair the candles cover.
    #[serde(rename = "pairAddress")]
    pub pair_address: String,
    /// Suggested display precision for the candle values, where `precision` is the decimal places and `minMove` the smallest step.
    #[serde(rename = "priceFormat")]
    pub price_format: TokenCandleUpdatePriceFormat,
    /// Length of each candle aggregation interval. Each candle's `time` is the Unix timestamp in seconds at the opening of its interval.
    pub timeframe: TokenCandleUpdateTimeframe,
    /// Address of the token the candles cover.
    #[serde(rename = "tokenAddress")]
    pub token_address: String,
}

impl TokenCandleUpdate {
    pub fn builder() -> TokenCandleUpdateBuilder {
        <TokenCandleUpdateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenCandleUpdateBuilder {
    candles: Option<Vec<CandleItem>>,
    chain: Option<TokenCandleUpdateChain>,
    has_more: Option<bool>,
    mode: Option<TokenCandleUpdateMode>,
    pair_address: Option<String>,
    price_format: Option<TokenCandleUpdatePriceFormat>,
    timeframe: Option<TokenCandleUpdateTimeframe>,
    token_address: Option<String>,
}

impl TokenCandleUpdateBuilder {
    pub fn candles(mut self, value: Vec<CandleItem>) -> Self {
        self.candles = Some(value);
        self
    }

    pub fn chain(mut self, value: TokenCandleUpdateChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    pub fn mode(mut self, value: TokenCandleUpdateMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn pair_address(mut self, value: impl Into<String>) -> Self {
        self.pair_address = Some(value.into());
        self
    }

    pub fn price_format(mut self, value: TokenCandleUpdatePriceFormat) -> Self {
        self.price_format = Some(value);
        self
    }

    pub fn timeframe(mut self, value: TokenCandleUpdateTimeframe) -> Self {
        self.timeframe = Some(value);
        self
    }

    pub fn token_address(mut self, value: impl Into<String>) -> Self {
        self.token_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenCandleUpdate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`candles`](TokenCandleUpdateBuilder::candles)
    /// - [`chain`](TokenCandleUpdateBuilder::chain)
    /// - [`has_more`](TokenCandleUpdateBuilder::has_more)
    /// - [`mode`](TokenCandleUpdateBuilder::mode)
    /// - [`pair_address`](TokenCandleUpdateBuilder::pair_address)
    /// - [`price_format`](TokenCandleUpdateBuilder::price_format)
    /// - [`timeframe`](TokenCandleUpdateBuilder::timeframe)
    /// - [`token_address`](TokenCandleUpdateBuilder::token_address)
    pub fn build(self) -> Result<TokenCandleUpdate, BuildError> {
        Ok(TokenCandleUpdate {
            candles: self
                .candles
                .ok_or_else(|| BuildError::missing_field("candles"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
            mode: self.mode.ok_or_else(|| BuildError::missing_field("mode"))?,
            pair_address: self
                .pair_address
                .ok_or_else(|| BuildError::missing_field("pair_address"))?,
            price_format: self
                .price_format
                .ok_or_else(|| BuildError::missing_field("price_format"))?,
            timeframe: self
                .timeframe
                .ok_or_else(|| BuildError::missing_field("timeframe"))?,
            token_address: self
                .token_address
                .ok_or_else(|| BuildError::missing_field("token_address"))?,
        })
    }
}
