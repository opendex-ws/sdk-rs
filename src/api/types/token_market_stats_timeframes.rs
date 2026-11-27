pub use crate::prelude::*;

/// Token market statistics for the fixed rolling windows of 5 minutes, 1 hour, 6 hours, and 24 hours.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenMarketStatsTimeframes {
    /// Market statistics for the previous 1 hour.
    #[serde(rename = "1h")]
    pub _1_h: TokenMarketTimeframeStats,
    /// Market statistics for the previous 24 hours.
    #[serde(rename = "24h")]
    pub _24_h: TokenMarketTimeframeStats,
    /// Market statistics for the previous 5 minutes.
    #[serde(rename = "5m")]
    pub _5_m: TokenMarketTimeframeStats,
    /// Market statistics for the previous 6 hours.
    #[serde(rename = "6h")]
    pub _6_h: TokenMarketTimeframeStats,
}

impl TokenMarketStatsTimeframes {
    pub fn builder() -> TokenMarketStatsTimeframesBuilder {
        <TokenMarketStatsTimeframesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketStatsTimeframesBuilder {
    _1_h: Option<TokenMarketTimeframeStats>,
    _24_h: Option<TokenMarketTimeframeStats>,
    _5_m: Option<TokenMarketTimeframeStats>,
    _6_h: Option<TokenMarketTimeframeStats>,
}

impl TokenMarketStatsTimeframesBuilder {
    pub fn _1_h(mut self, value: TokenMarketTimeframeStats) -> Self {
        self._1_h = Some(value);
        self
    }

    pub fn _24_h(mut self, value: TokenMarketTimeframeStats) -> Self {
        self._24_h = Some(value);
        self
    }

    pub fn _5_m(mut self, value: TokenMarketTimeframeStats) -> Self {
        self._5_m = Some(value);
        self
    }

    pub fn _6_h(mut self, value: TokenMarketTimeframeStats) -> Self {
        self._6_h = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketStatsTimeframes`].
    /// This method will fail if any of the following fields are not set:
    /// - [`_1_h`](TokenMarketStatsTimeframesBuilder::_1_h)
    /// - [`_24_h`](TokenMarketStatsTimeframesBuilder::_24_h)
    /// - [`_5_m`](TokenMarketStatsTimeframesBuilder::_5_m)
    /// - [`_6_h`](TokenMarketStatsTimeframesBuilder::_6_h)
    pub fn build(self) -> Result<TokenMarketStatsTimeframes, BuildError> {
        Ok(TokenMarketStatsTimeframes {
            _1_h: self._1_h.ok_or_else(|| BuildError::missing_field("_1_h"))?,
            _24_h: self._24_h.ok_or_else(|| BuildError::missing_field("_24_h"))?,
            _5_m: self._5_m.ok_or_else(|| BuildError::missing_field("_5_m"))?,
            _6_h: self._6_h.ok_or_else(|| BuildError::missing_field("_6_h"))?,
        })
    }
}
