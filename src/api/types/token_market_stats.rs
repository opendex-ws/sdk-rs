pub use crate::prelude::*;

/// Token-market activity summary with aggregate totals and rolling statistics for the `5m`, `1h`, `6h`, and `24h` windows.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenMarketStats {
    /// Statistics for the last 5 minutes, 1 hour, 6 hours, and 24 hours, keyed `5m`, `1h`, `6h`, and `24h`.
    pub timeframes: TokenMarketStatsTimeframes,
    /// Volume and trade counts over the last 24 hours.
    pub total: TokenMarketStatsTotal,
}

impl TokenMarketStats {
    pub fn builder() -> TokenMarketStatsBuilder {
        <TokenMarketStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketStatsBuilder {
    timeframes: Option<TokenMarketStatsTimeframes>,
    total: Option<TokenMarketStatsTotal>,
}

impl TokenMarketStatsBuilder {
    pub fn timeframes(mut self, value: TokenMarketStatsTimeframes) -> Self {
        self.timeframes = Some(value);
        self
    }

    pub fn total(mut self, value: TokenMarketStatsTotal) -> Self {
        self.total = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`timeframes`](TokenMarketStatsBuilder::timeframes)
    /// - [`total`](TokenMarketStatsBuilder::total)
    pub fn build(self) -> Result<TokenMarketStats, BuildError> {
        Ok(TokenMarketStats {
            timeframes: self
                .timeframes
                .ok_or_else(|| BuildError::missing_field("timeframes"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
        })
    }
}
