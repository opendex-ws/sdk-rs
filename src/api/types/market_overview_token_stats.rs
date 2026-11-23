pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketOverviewTokenStats {
    /// Distinct tokens created during each window.
    pub created: MarketOverviewCountSeries,
    #[serde(rename = "createdChangePct")]
    pub created_change_pct: MarketOverviewChangeSeries,
    /// Distinct migration destinations, attributed to their source launchpad.
    pub migrations: MarketOverviewCountSeries,
    #[serde(rename = "migrationsChangePct")]
    pub migrations_change_pct: MarketOverviewChangeSeries,
}

impl MarketOverviewTokenStats {
    pub fn builder() -> MarketOverviewTokenStatsBuilder {
        <MarketOverviewTokenStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewTokenStatsBuilder {
    created: Option<MarketOverviewCountSeries>,
    created_change_pct: Option<MarketOverviewChangeSeries>,
    migrations: Option<MarketOverviewCountSeries>,
    migrations_change_pct: Option<MarketOverviewChangeSeries>,
}

impl MarketOverviewTokenStatsBuilder {
    pub fn created(mut self, value: MarketOverviewCountSeries) -> Self {
        self.created = Some(value);
        self
    }

    pub fn created_change_pct(mut self, value: MarketOverviewChangeSeries) -> Self {
        self.created_change_pct = Some(value);
        self
    }

    pub fn migrations(mut self, value: MarketOverviewCountSeries) -> Self {
        self.migrations = Some(value);
        self
    }

    pub fn migrations_change_pct(mut self, value: MarketOverviewChangeSeries) -> Self {
        self.migrations_change_pct = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewTokenStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created`](MarketOverviewTokenStatsBuilder::created)
    /// - [`created_change_pct`](MarketOverviewTokenStatsBuilder::created_change_pct)
    /// - [`migrations`](MarketOverviewTokenStatsBuilder::migrations)
    /// - [`migrations_change_pct`](MarketOverviewTokenStatsBuilder::migrations_change_pct)
    pub fn build(self) -> Result<MarketOverviewTokenStats, BuildError> {
        Ok(MarketOverviewTokenStats {
            created: self
                .created
                .ok_or_else(|| BuildError::missing_field("created"))?,
            created_change_pct: self
                .created_change_pct
                .ok_or_else(|| BuildError::missing_field("created_change_pct"))?,
            migrations: self
                .migrations
                .ok_or_else(|| BuildError::missing_field("migrations"))?,
            migrations_change_pct: self
                .migrations_change_pct
                .ok_or_else(|| BuildError::missing_field("migrations_change_pct"))?,
        })
    }
}
