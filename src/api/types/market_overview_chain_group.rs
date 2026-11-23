pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MarketOverviewChainGroup {
    pub activity: MarketOverviewActivity,
    pub chain: MarketOverviewChainGroupChain,
    #[serde(rename = "tokenStats")]
    pub token_stats: MarketOverviewTokenStats,
}

impl MarketOverviewChainGroup {
    pub fn builder() -> MarketOverviewChainGroupBuilder {
        <MarketOverviewChainGroupBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewChainGroupBuilder {
    activity: Option<MarketOverviewActivity>,
    chain: Option<MarketOverviewChainGroupChain>,
    token_stats: Option<MarketOverviewTokenStats>,
}

impl MarketOverviewChainGroupBuilder {
    pub fn activity(mut self, value: MarketOverviewActivity) -> Self {
        self.activity = Some(value);
        self
    }

    pub fn chain(mut self, value: MarketOverviewChainGroupChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn token_stats(mut self, value: MarketOverviewTokenStats) -> Self {
        self.token_stats = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewChainGroup`].
    /// This method will fail if any of the following fields are not set:
    /// - [`activity`](MarketOverviewChainGroupBuilder::activity)
    /// - [`chain`](MarketOverviewChainGroupBuilder::chain)
    /// - [`token_stats`](MarketOverviewChainGroupBuilder::token_stats)
    pub fn build(self) -> Result<MarketOverviewChainGroup, BuildError> {
        Ok(MarketOverviewChainGroup {
            activity: self
                .activity
                .ok_or_else(|| BuildError::missing_field("activity"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            token_stats: self
                .token_stats
                .ok_or_else(|| BuildError::missing_field("token_stats"))?,
        })
    }
}
