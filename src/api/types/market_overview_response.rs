pub use crate::prelude::*;

/// Market statistics for the 5m, 1h, 6h, and 24h windows.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MarketOverviewResponse {
    #[serde(rename = "byChain")]
    pub by_chain: Vec<MarketOverviewChainGroup>,
    #[serde(rename = "byDexProtocol")]
    pub by_dex_protocol: Vec<MarketOverviewNamedActivity>,
    /// Activity and token lifecycle counts grouped by launchpad.
    #[serde(rename = "byLaunchpad")]
    pub by_launchpad: Vec<MarketOverviewNamedAggregate>,
    /// Recognized execution programs only; unattributed activity remains in totals.
    #[serde(rename = "byTradingPlatform")]
    pub by_trading_platform: Vec<MarketOverviewNamedActivity>,
    /// AUTO fees by chain. Null means unavailable, unsupported, or stale; zero tips are valid.
    #[serde(rename = "feeEstimates")]
    pub fee_estimates: HashMap<String, Option<MarketOverviewResponseFeeEstimatesValue>>,
    /// Rolling 24-hour migration estimates, separate from trading activity.
    #[serde(rename = "migrationEstimates")]
    pub migration_estimates: Vec<ScannerMigrationEstimate>,
    /// All supported market activity.
    pub total: MarketOverviewAggregate,
}

impl MarketOverviewResponse {
    pub fn builder() -> MarketOverviewResponseBuilder {
        <MarketOverviewResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewResponseBuilder {
    by_chain: Option<Vec<MarketOverviewChainGroup>>,
    by_dex_protocol: Option<Vec<MarketOverviewNamedActivity>>,
    by_launchpad: Option<Vec<MarketOverviewNamedAggregate>>,
    by_trading_platform: Option<Vec<MarketOverviewNamedActivity>>,
    fee_estimates: Option<HashMap<String, Option<MarketOverviewResponseFeeEstimatesValue>>>,
    migration_estimates: Option<Vec<ScannerMigrationEstimate>>,
    total: Option<MarketOverviewAggregate>,
}

impl MarketOverviewResponseBuilder {
    pub fn by_chain(mut self, value: Vec<MarketOverviewChainGroup>) -> Self {
        self.by_chain = Some(value);
        self
    }

    pub fn by_dex_protocol(mut self, value: Vec<MarketOverviewNamedActivity>) -> Self {
        self.by_dex_protocol = Some(value);
        self
    }

    pub fn by_launchpad(mut self, value: Vec<MarketOverviewNamedAggregate>) -> Self {
        self.by_launchpad = Some(value);
        self
    }

    pub fn by_trading_platform(mut self, value: Vec<MarketOverviewNamedActivity>) -> Self {
        self.by_trading_platform = Some(value);
        self
    }

    pub fn fee_estimates(
        mut self,
        value: HashMap<String, Option<MarketOverviewResponseFeeEstimatesValue>>,
    ) -> Self {
        self.fee_estimates = Some(value);
        self
    }

    pub fn migration_estimates(mut self, value: Vec<ScannerMigrationEstimate>) -> Self {
        self.migration_estimates = Some(value);
        self
    }

    pub fn total(mut self, value: MarketOverviewAggregate) -> Self {
        self.total = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`by_chain`](MarketOverviewResponseBuilder::by_chain)
    /// - [`by_dex_protocol`](MarketOverviewResponseBuilder::by_dex_protocol)
    /// - [`by_launchpad`](MarketOverviewResponseBuilder::by_launchpad)
    /// - [`by_trading_platform`](MarketOverviewResponseBuilder::by_trading_platform)
    /// - [`fee_estimates`](MarketOverviewResponseBuilder::fee_estimates)
    /// - [`migration_estimates`](MarketOverviewResponseBuilder::migration_estimates)
    /// - [`total`](MarketOverviewResponseBuilder::total)
    pub fn build(self) -> Result<MarketOverviewResponse, BuildError> {
        Ok(MarketOverviewResponse {
            by_chain: self
                .by_chain
                .ok_or_else(|| BuildError::missing_field("by_chain"))?,
            by_dex_protocol: self
                .by_dex_protocol
                .ok_or_else(|| BuildError::missing_field("by_dex_protocol"))?,
            by_launchpad: self
                .by_launchpad
                .ok_or_else(|| BuildError::missing_field("by_launchpad"))?,
            by_trading_platform: self
                .by_trading_platform
                .ok_or_else(|| BuildError::missing_field("by_trading_platform"))?,
            fee_estimates: self
                .fee_estimates
                .ok_or_else(|| BuildError::missing_field("fee_estimates"))?,
            migration_estimates: self
                .migration_estimates
                .ok_or_else(|| BuildError::missing_field("migration_estimates"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
        })
    }
}
