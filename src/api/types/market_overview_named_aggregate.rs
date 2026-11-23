pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MarketOverviewNamedAggregate {
    pub activity: MarketOverviewActivity,
    pub id: String,
    #[serde(rename = "tokenStats")]
    pub token_stats: MarketOverviewTokenStats,
}

impl MarketOverviewNamedAggregate {
    pub fn builder() -> MarketOverviewNamedAggregateBuilder {
        <MarketOverviewNamedAggregateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewNamedAggregateBuilder {
    activity: Option<MarketOverviewActivity>,
    id: Option<String>,
    token_stats: Option<MarketOverviewTokenStats>,
}

impl MarketOverviewNamedAggregateBuilder {
    pub fn activity(mut self, value: MarketOverviewActivity) -> Self {
        self.activity = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn token_stats(mut self, value: MarketOverviewTokenStats) -> Self {
        self.token_stats = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewNamedAggregate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`activity`](MarketOverviewNamedAggregateBuilder::activity)
    /// - [`id`](MarketOverviewNamedAggregateBuilder::id)
    /// - [`token_stats`](MarketOverviewNamedAggregateBuilder::token_stats)
    pub fn build(self) -> Result<MarketOverviewNamedAggregate, BuildError> {
        Ok(MarketOverviewNamedAggregate {
            activity: self
                .activity
                .ok_or_else(|| BuildError::missing_field("activity"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            token_stats: self
                .token_stats
                .ok_or_else(|| BuildError::missing_field("token_stats"))?,
        })
    }
}
