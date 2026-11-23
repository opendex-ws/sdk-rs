pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScannerMigrationEstimate {
    pub chain: ScannerMigrationEstimateChain,
    /// Median of at least three tokens graduated in 24 hours. Uses the last source-curve
    /// USD trade and supply available at capture; not a fixed protocol threshold.
    #[serde(rename = "estimatedMigrationMarketCapUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub estimated_migration_market_cap_usd: Option<f64>,
    /// Exact unrounded decimal string, or `null` when the estimate is unavailable.
    #[serde(rename = "estimatedMigrationMarketCapUsdStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_migration_market_cap_usd_str: Option<String>,
    pub id: String,
}

impl ScannerMigrationEstimate {
    pub fn builder() -> ScannerMigrationEstimateBuilder {
        <ScannerMigrationEstimateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerMigrationEstimateBuilder {
    chain: Option<ScannerMigrationEstimateChain>,
    estimated_migration_market_cap_usd: Option<f64>,
    estimated_migration_market_cap_usd_str: Option<String>,
    id: Option<String>,
}

impl ScannerMigrationEstimateBuilder {
    pub fn chain(mut self, value: ScannerMigrationEstimateChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn estimated_migration_market_cap_usd(mut self, value: f64) -> Self {
        self.estimated_migration_market_cap_usd = Some(value);
        self
    }

    pub fn estimated_migration_market_cap_usd_str(mut self, value: impl Into<String>) -> Self {
        self.estimated_migration_market_cap_usd_str = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ScannerMigrationEstimate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chain`](ScannerMigrationEstimateBuilder::chain)
    /// - [`id`](ScannerMigrationEstimateBuilder::id)
    pub fn build(self) -> Result<ScannerMigrationEstimate, BuildError> {
        Ok(ScannerMigrationEstimate {
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            estimated_migration_market_cap_usd: self.estimated_migration_market_cap_usd,
            estimated_migration_market_cap_usd_str: self.estimated_migration_market_cap_usd_str,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
        })
    }
}
