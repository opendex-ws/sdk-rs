pub use crate::prelude::*;

/// Query parameters for token_candles
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TokenCandlesQueryRequest {
    /// Interval each candle covers.
    pub timeframe: CandleFrame,
    /// Whether the candle values are token price or market cap. Defaults to `price`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<CandleMode>,
    /// Inclusive start of the window, as Unix epoch seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<i64>,
    /// Inclusive end of the window, as Unix epoch seconds. Defaults to now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<i64>,
    /// Maximum candles to return. Defaults to 300 and is capped at 5000. It cannot be combined with both `from` and `to`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
}

impl TokenCandlesQueryRequest {
    pub fn builder() -> TokenCandlesQueryRequestBuilder {
        <TokenCandlesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenCandlesQueryRequestBuilder {
    timeframe: Option<CandleFrame>,
    mode: Option<CandleMode>,
    from: Option<i64>,
    to: Option<i64>,
    count: Option<i64>,
}

impl TokenCandlesQueryRequestBuilder {
    pub fn timeframe(mut self, value: CandleFrame) -> Self {
        self.timeframe = Some(value);
        self
    }

    pub fn mode(mut self, value: CandleMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn from(mut self, value: i64) -> Self {
        self.from = Some(value);
        self
    }

    pub fn to(mut self, value: i64) -> Self {
        self.to = Some(value);
        self
    }

    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenCandlesQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`timeframe`](TokenCandlesQueryRequestBuilder::timeframe)
    pub fn build(self) -> Result<TokenCandlesQueryRequest, BuildError> {
        Ok(TokenCandlesQueryRequest {
            timeframe: self
                .timeframe
                .ok_or_else(|| BuildError::missing_field("timeframe"))?,
            mode: self.mode,
            from: self.from,
            to: self.to,
            count: self.count,
        })
    }
}
