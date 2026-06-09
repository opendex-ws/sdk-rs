pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AutobuyBotDetailedStatsResponse {
    #[serde(rename = "balanceChanges")]
    #[serde(default)]
    pub balance_changes: Vec<BotBalanceChange>,
    #[serde(default)]
    pub stats: BotDetailedStats,
}

impl AutobuyBotDetailedStatsResponse {
    pub fn builder() -> AutobuyBotDetailedStatsResponseBuilder {
        <AutobuyBotDetailedStatsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutobuyBotDetailedStatsResponseBuilder {
    balance_changes: Option<Vec<BotBalanceChange>>,
    stats: Option<BotDetailedStats>,
}

impl AutobuyBotDetailedStatsResponseBuilder {
    pub fn balance_changes(mut self, value: Vec<BotBalanceChange>) -> Self {
        self.balance_changes = Some(value);
        self
    }

    pub fn stats(mut self, value: BotDetailedStats) -> Self {
        self.stats = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutobuyBotDetailedStatsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`balance_changes`](AutobuyBotDetailedStatsResponseBuilder::balance_changes)
    /// - [`stats`](AutobuyBotDetailedStatsResponseBuilder::stats)
    pub fn build(self) -> Result<AutobuyBotDetailedStatsResponse, BuildError> {
        Ok(AutobuyBotDetailedStatsResponse {
            balance_changes: self
                .balance_changes
                .ok_or_else(|| BuildError::missing_field("balance_changes"))?,
            stats: self
                .stats
                .ok_or_else(|| BuildError::missing_field("stats"))?,
        })
    }
}
