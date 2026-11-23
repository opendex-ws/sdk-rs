pub use crate::prelude::*;

/// Summarizes a token pair’s migration state and progress as a nonnegative percentage-point value; for example, 50 represents 50%.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenMigrationSummary {
    /// Indicates whether the token pair has migrated to a destination pair.
    pub migrated: bool,
    /// How far the token has moved along its bonding curve. `100` means migration is under way or done.
    #[serde(rename = "migrationPct")]
    #[serde(with = "crate::core::number_serializers")]
    pub migration_pct: f64,
}

impl TokenMigrationSummary {
    pub fn builder() -> TokenMigrationSummaryBuilder {
        <TokenMigrationSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMigrationSummaryBuilder {
    migrated: Option<bool>,
    migration_pct: Option<f64>,
}

impl TokenMigrationSummaryBuilder {
    pub fn migrated(mut self, value: bool) -> Self {
        self.migrated = Some(value);
        self
    }

    pub fn migration_pct(mut self, value: f64) -> Self {
        self.migration_pct = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMigrationSummary`].
    /// This method will fail if any of the following fields are not set:
    /// - [`migrated`](TokenMigrationSummaryBuilder::migrated)
    /// - [`migration_pct`](TokenMigrationSummaryBuilder::migration_pct)
    pub fn build(self) -> Result<TokenMigrationSummary, BuildError> {
        Ok(TokenMigrationSummary {
            migrated: self
                .migrated
                .ok_or_else(|| BuildError::missing_field("migrated"))?,
            migration_pct: self
                .migration_pct
                .ok_or_else(|| BuildError::missing_field("migration_pct"))?,
        })
    }
}
