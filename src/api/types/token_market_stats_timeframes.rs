pub use crate::prelude::*;

/// Token market statistics for the fixed rolling windows of 5 minutes, 1 hour, 6 hours, and 24 hours.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenMarketStatsTimeframes {
    /// Market statistics for the previous 1 hour.
    pub _1h: TokenMarketTimeframeStats,
    /// Market statistics for the previous 24 hours.
    pub _24h: TokenMarketTimeframeStats,
    /// Market statistics for the previous 5 minutes.
    pub _5m: TokenMarketTimeframeStats,
    /// Market statistics for the previous 6 hours.
    pub _6h: TokenMarketTimeframeStats,
}

impl TokenMarketStatsTimeframes {
    pub fn builder() -> TokenMarketStatsTimeframesBuilder {
        <TokenMarketStatsTimeframesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketStatsTimeframesBuilder {
    _1h: Option<TokenMarketTimeframeStats>,
    _24h: Option<TokenMarketTimeframeStats>,
    _5m: Option<TokenMarketTimeframeStats>,
    _6h: Option<TokenMarketTimeframeStats>,
}

impl TokenMarketStatsTimeframesBuilder {
    pub fn _1h(mut self, value: TokenMarketTimeframeStats) -> Self {
        self._1h = Some(value);
        self
    }

    pub fn _24h(mut self, value: TokenMarketTimeframeStats) -> Self {
        self._24h = Some(value);
        self
    }

    pub fn _5m(mut self, value: TokenMarketTimeframeStats) -> Self {
        self._5m = Some(value);
        self
    }

    pub fn _6h(mut self, value: TokenMarketTimeframeStats) -> Self {
        self._6h = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketStatsTimeframes`].
    /// This method will fail if any of the following fields are not set:
    /// - [`_1h`](TokenMarketStatsTimeframesBuilder::_1h)
    /// - [`_24h`](TokenMarketStatsTimeframesBuilder::_24h)
    /// - [`_5m`](TokenMarketStatsTimeframesBuilder::_5m)
    /// - [`_6h`](TokenMarketStatsTimeframesBuilder::_6h)
    pub fn build(self) -> Result<TokenMarketStatsTimeframes, BuildError> {
        Ok(TokenMarketStatsTimeframes {
            _1h: self._1h.ok_or_else(|| BuildError::missing_field("_1h"))?,
            _24h: self._24h.ok_or_else(|| BuildError::missing_field("_24h"))?,
            _5m: self._5m.ok_or_else(|| BuildError::missing_field("_5m"))?,
            _6h: self._6h.ok_or_else(|| BuildError::missing_field("_6h"))?,
        })
    }
}
