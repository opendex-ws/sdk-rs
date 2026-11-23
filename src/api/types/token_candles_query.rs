pub use crate::prelude::*;

/// Filters token candle results. `timeframe` is required and selects the aggregation interval; `mode` selects price or market-capitalization candles. `count` and the `from`/`to` range are optional.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TokenCandlesQuery {
    /// How many candles to return. Defaults to 300 and is capped at 5000. It cannot join both `from` and `to`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// Oldest candle-open time to return, as Unix epoch seconds. It cannot join both `to` and `count`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<i64>,
    /// Whether candle values are token price or market capitalization. Defaults to `price`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<CandleMode>,
    /// Required candle aggregation interval.
    pub timeframe: CandleFrame,
    /// Newest candle-open time to return, as Unix epoch seconds. It cannot join both `from` and `count`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<i64>,
}

impl TokenCandlesQuery {
    pub fn builder() -> TokenCandlesQueryBuilder {
        <TokenCandlesQueryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenCandlesQueryBuilder {
    count: Option<i64>,
    from: Option<i64>,
    mode: Option<CandleMode>,
    timeframe: Option<CandleFrame>,
    to: Option<i64>,
}

impl TokenCandlesQueryBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn from(mut self, value: i64) -> Self {
        self.from = Some(value);
        self
    }

    pub fn mode(mut self, value: CandleMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn timeframe(mut self, value: CandleFrame) -> Self {
        self.timeframe = Some(value);
        self
    }

    pub fn to(mut self, value: i64) -> Self {
        self.to = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenCandlesQuery`].
    /// This method will fail if any of the following fields are not set:
    /// - [`timeframe`](TokenCandlesQueryBuilder::timeframe)
    pub fn build(self) -> Result<TokenCandlesQuery, BuildError> {
        Ok(TokenCandlesQuery {
            count: self.count,
            from: self.from,
            mode: self.mode,
            timeframe: self
                .timeframe
                .ok_or_else(|| BuildError::missing_field("timeframe"))?,
            to: self.to,
        })
    }
}
