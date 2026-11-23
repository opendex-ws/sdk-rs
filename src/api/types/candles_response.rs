pub use crate::prelude::*;

/// OHLCV candles for the requested timeframe and mode, ordered from oldest to newest, with pagination and numeric-format metadata.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CandlesResponse {
    /// OHLCV candles for the window, oldest first.
    pub candles: Vec<CandleItem>,
    /// Whether older candles exist before this window. Fetch them by sending `to` earlier than the oldest candle here. Always `false` when the request sets `from`.
    #[serde(rename = "hasMore")]
    pub has_more: bool,
    /// Whether the OHLC values are token price or market cap, both in USD. Defaults to `price`.
    pub mode: CandlesResponseMode,
    /// Suggested display precision for the OHLC values, where `precision` is the number of decimal places and `minMove` the smallest step. In `marketCap` mode the values stay USD prices when no conversion is available.
    #[serde(rename = "priceFormat")]
    pub price_format: CandlesResponsePriceFormat,
    /// The aggregation interval represented by each returned candle.
    pub timeframe: CandlesResponseTimeframe,
}

impl CandlesResponse {
    pub fn builder() -> CandlesResponseBuilder {
        <CandlesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CandlesResponseBuilder {
    candles: Option<Vec<CandleItem>>,
    has_more: Option<bool>,
    mode: Option<CandlesResponseMode>,
    price_format: Option<CandlesResponsePriceFormat>,
    timeframe: Option<CandlesResponseTimeframe>,
}

impl CandlesResponseBuilder {
    pub fn candles(mut self, value: Vec<CandleItem>) -> Self {
        self.candles = Some(value);
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    pub fn mode(mut self, value: CandlesResponseMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn price_format(mut self, value: CandlesResponsePriceFormat) -> Self {
        self.price_format = Some(value);
        self
    }

    pub fn timeframe(mut self, value: CandlesResponseTimeframe) -> Self {
        self.timeframe = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CandlesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`candles`](CandlesResponseBuilder::candles)
    /// - [`has_more`](CandlesResponseBuilder::has_more)
    /// - [`mode`](CandlesResponseBuilder::mode)
    /// - [`price_format`](CandlesResponseBuilder::price_format)
    /// - [`timeframe`](CandlesResponseBuilder::timeframe)
    pub fn build(self) -> Result<CandlesResponse, BuildError> {
        Ok(CandlesResponse {
            candles: self
                .candles
                .ok_or_else(|| BuildError::missing_field("candles"))?,
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
            mode: self.mode.ok_or_else(|| BuildError::missing_field("mode"))?,
            price_format: self
                .price_format
                .ok_or_else(|| BuildError::missing_field("price_format"))?,
            timeframe: self
                .timeframe
                .ok_or_else(|| BuildError::missing_field("timeframe"))?,
        })
    }
}
