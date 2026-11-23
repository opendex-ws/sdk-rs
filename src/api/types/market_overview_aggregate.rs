pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MarketOverviewAggregate {
    pub activity: MarketOverviewActivity,
    #[serde(rename = "tokenStats")]
    pub token_stats: MarketOverviewTokenStats,
}

impl MarketOverviewAggregate {
    pub fn builder() -> MarketOverviewAggregateBuilder {
        <MarketOverviewAggregateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewAggregateBuilder {
    activity: Option<MarketOverviewActivity>,
    token_stats: Option<MarketOverviewTokenStats>,
}

impl MarketOverviewAggregateBuilder {
    pub fn activity(mut self, value: MarketOverviewActivity) -> Self {
        self.activity = Some(value);
        self
    }

    pub fn token_stats(mut self, value: MarketOverviewTokenStats) -> Self {
        self.token_stats = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewAggregate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`activity`](MarketOverviewAggregateBuilder::activity)
    /// - [`token_stats`](MarketOverviewAggregateBuilder::token_stats)
    pub fn build(self) -> Result<MarketOverviewAggregate, BuildError> {
        Ok(MarketOverviewAggregate {
            activity: self
                .activity
                .ok_or_else(|| BuildError::missing_field("activity"))?,
            token_stats: self
                .token_stats
                .ok_or_else(|| BuildError::missing_field("token_stats"))?,
        })
    }
}
