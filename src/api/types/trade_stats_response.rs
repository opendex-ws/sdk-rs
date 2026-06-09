pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeStatsResponse {
    #[serde(default)]
    pub chains: Vec<ChainTradeStats>,
    #[serde(rename = "recentSwaps")]
    #[serde(default)]
    pub recent_swaps: Vec<RecentSwap>,
}

impl TradeStatsResponse {
    pub fn builder() -> TradeStatsResponseBuilder {
        <TradeStatsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeStatsResponseBuilder {
    chains: Option<Vec<ChainTradeStats>>,
    recent_swaps: Option<Vec<RecentSwap>>,
}

impl TradeStatsResponseBuilder {
    pub fn chains(mut self, value: Vec<ChainTradeStats>) -> Self {
        self.chains = Some(value);
        self
    }

    pub fn recent_swaps(mut self, value: Vec<RecentSwap>) -> Self {
        self.recent_swaps = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeStatsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chains`](TradeStatsResponseBuilder::chains)
    /// - [`recent_swaps`](TradeStatsResponseBuilder::recent_swaps)
    pub fn build(self) -> Result<TradeStatsResponse, BuildError> {
        Ok(TradeStatsResponse {
            chains: self
                .chains
                .ok_or_else(|| BuildError::missing_field("chains"))?,
            recent_swaps: self
                .recent_swaps
                .ok_or_else(|| BuildError::missing_field("recent_swaps"))?,
        })
    }
}
