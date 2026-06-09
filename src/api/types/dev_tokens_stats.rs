pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DevTokensStats {
    #[serde(rename = "highestMcap")]
    #[serde(default)]
    pub highest_mcap: StringEncodedDecimal,
    #[serde(rename = "highestMcapSymbol")]
    #[serde(default)]
    pub highest_mcap_symbol: String,
    #[serde(default)]
    pub migrated: i64,
    #[serde(rename = "notMigrated")]
    #[serde(default)]
    pub not_migrated: i64,
    #[serde(default)]
    pub total: i64,
}

impl DevTokensStats {
    pub fn builder() -> DevTokensStatsBuilder {
        <DevTokensStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DevTokensStatsBuilder {
    highest_mcap: Option<StringEncodedDecimal>,
    highest_mcap_symbol: Option<String>,
    migrated: Option<i64>,
    not_migrated: Option<i64>,
    total: Option<i64>,
}

impl DevTokensStatsBuilder {
    pub fn highest_mcap(mut self, value: StringEncodedDecimal) -> Self {
        self.highest_mcap = Some(value);
        self
    }

    pub fn highest_mcap_symbol(mut self, value: impl Into<String>) -> Self {
        self.highest_mcap_symbol = Some(value.into());
        self
    }

    pub fn migrated(mut self, value: i64) -> Self {
        self.migrated = Some(value);
        self
    }

    pub fn not_migrated(mut self, value: i64) -> Self {
        self.not_migrated = Some(value);
        self
    }

    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DevTokensStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`highest_mcap`](DevTokensStatsBuilder::highest_mcap)
    /// - [`highest_mcap_symbol`](DevTokensStatsBuilder::highest_mcap_symbol)
    /// - [`migrated`](DevTokensStatsBuilder::migrated)
    /// - [`not_migrated`](DevTokensStatsBuilder::not_migrated)
    /// - [`total`](DevTokensStatsBuilder::total)
    pub fn build(self) -> Result<DevTokensStats, BuildError> {
        Ok(DevTokensStats {
            highest_mcap: self
                .highest_mcap
                .ok_or_else(|| BuildError::missing_field("highest_mcap"))?,
            highest_mcap_symbol: self
                .highest_mcap_symbol
                .ok_or_else(|| BuildError::missing_field("highest_mcap_symbol"))?,
            migrated: self
                .migrated
                .ok_or_else(|| BuildError::missing_field("migrated"))?,
            not_migrated: self
                .not_migrated
                .ok_or_else(|| BuildError::missing_field("not_migrated"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
        })
    }
}
