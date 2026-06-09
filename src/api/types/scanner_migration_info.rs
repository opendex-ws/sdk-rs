pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerMigrationInfo {
    #[serde(rename = "migratedFromCreatedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migrated_from_created_at: Option<DateTime<FixedOffset>>,
    #[serde(rename = "migratedFromPair")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migrated_from_pair: Option<String>,
    #[serde(rename = "migratedFromPlatform")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migrated_from_platform: Option<DexFilter>,
    #[serde(rename = "migratedFromRouter")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migrated_from_router: Option<String>,
    #[serde(default)]
    pub progress: StringEncodedDecimal,
}

impl ScannerMigrationInfo {
    pub fn builder() -> ScannerMigrationInfoBuilder {
        <ScannerMigrationInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerMigrationInfoBuilder {
    migrated_from_created_at: Option<DateTime<FixedOffset>>,
    migrated_from_pair: Option<String>,
    migrated_from_platform: Option<DexFilter>,
    migrated_from_router: Option<String>,
    progress: Option<StringEncodedDecimal>,
}

impl ScannerMigrationInfoBuilder {
    pub fn migrated_from_created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.migrated_from_created_at = Some(value);
        self
    }

    pub fn migrated_from_pair(mut self, value: impl Into<String>) -> Self {
        self.migrated_from_pair = Some(value.into());
        self
    }

    pub fn migrated_from_platform(mut self, value: DexFilter) -> Self {
        self.migrated_from_platform = Some(value);
        self
    }

    pub fn migrated_from_router(mut self, value: impl Into<String>) -> Self {
        self.migrated_from_router = Some(value.into());
        self
    }

    pub fn progress(mut self, value: StringEncodedDecimal) -> Self {
        self.progress = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerMigrationInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`progress`](ScannerMigrationInfoBuilder::progress)
    pub fn build(self) -> Result<ScannerMigrationInfo, BuildError> {
        Ok(ScannerMigrationInfo {
            migrated_from_created_at: self.migrated_from_created_at,
            migrated_from_pair: self.migrated_from_pair,
            migrated_from_platform: self.migrated_from_platform,
            migrated_from_router: self.migrated_from_router,
            progress: self
                .progress
                .ok_or_else(|| BuildError::missing_field("progress"))?,
        })
    }
}
