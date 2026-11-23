pub use crate::prelude::*;

/// Pagination and filter settings for the bots page's balance-changes section.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotsBalanceChangesPageSource {
    /// Filter balance changes by chain. Use SOL and RH; omit or set to `null` to apply no chain filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Page to fetch. Omit it to start at the newest entries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Maximum entries in the page. Defaults to 20, capped at 100. `0` is rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Filter balance changes by source family. Use CALLER, TG, LIST, or WALLET; omit or set to `null` to apply no source-family filter.
    #[serde(rename = "sourceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<CallerSource>,
}

impl BotsBalanceChangesPageSource {
    pub fn builder() -> BotsBalanceChangesPageSourceBuilder {
        <BotsBalanceChangesPageSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsBalanceChangesPageSourceBuilder {
    chain: Option<Chain>,
    cursor: Option<String>,
    limit: Option<i64>,
    source_type: Option<CallerSource>,
}

impl BotsBalanceChangesPageSourceBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn source_type(mut self, value: CallerSource) -> Self {
        self.source_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotsBalanceChangesPageSource`].
    pub fn build(self) -> Result<BotsBalanceChangesPageSource, BuildError> {
        Ok(BotsBalanceChangesPageSource {
            chain: self.chain,
            cursor: self.cursor,
            limit: self.limit,
            source_type: self.source_type,
        })
    }
}
