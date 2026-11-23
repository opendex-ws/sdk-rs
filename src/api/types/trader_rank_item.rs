pub use crate::prelude::*;

/// A ranked trader overview with statistics for the selected time range and an aggregate of the trader’s baseline trading activity.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TraderRankItem {
    #[serde(flatten)]
    pub trader_overview_fields: TraderOverview,
    /// The trader's 90-day statistics, whatever `timeRange` is set to. `stats` holds the same figures for the selected range.
    #[serde(rename = "totalStats")]
    pub total_stats: TraderPnlStats,
}

impl TraderRankItem {
    pub fn builder() -> TraderRankItemBuilder {
        <TraderRankItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderRankItemBuilder {
    trader_overview_fields: Option<TraderOverview>,
    total_stats: Option<TraderPnlStats>,
}

impl TraderRankItemBuilder {
    pub fn trader_overview_fields(mut self, value: TraderOverview) -> Self {
        self.trader_overview_fields = Some(value);
        self
    }

    pub fn total_stats(mut self, value: TraderPnlStats) -> Self {
        self.total_stats = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TraderRankItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trader_overview_fields`](TraderRankItemBuilder::trader_overview_fields)
    /// - [`total_stats`](TraderRankItemBuilder::total_stats)
    pub fn build(self) -> Result<TraderRankItem, BuildError> {
        Ok(TraderRankItem {
            trader_overview_fields: self
                .trader_overview_fields
                .ok_or_else(|| BuildError::missing_field("trader_overview_fields"))?,
            total_stats: self
                .total_stats
                .ok_or_else(|| BuildError::missing_field("total_stats"))?,
        })
    }
}
