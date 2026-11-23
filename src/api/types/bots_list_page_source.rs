pub use crate::prelude::*;

/// Optional pagination and filter parameters for listing the user's bots.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotsListPageSource {
    /// Filters bots by chain. Accepted values are SOL and RH; `null` or omission applies no chain filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Opaque cursor identifying the position after which to continue the bots page. Null or omission starts from the beginning; an invalid cursor is rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Maximum bots in the page. Defaults to 20, capped at 100. `0` is rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Filters bots by source category. Accepted values are CALLER, TG, LIST, and WALLET; `null` or omission applies no source-type filter.
    #[serde(rename = "sourceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<CallerSource>,
    /// Filters bots by active or paused status. Omit it to include both statuses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<BotStatus>,
}

impl BotsListPageSource {
    pub fn builder() -> BotsListPageSourceBuilder {
        <BotsListPageSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsListPageSourceBuilder {
    chain: Option<Chain>,
    cursor: Option<String>,
    limit: Option<i64>,
    source_type: Option<CallerSource>,
    status: Option<BotStatus>,
}

impl BotsListPageSourceBuilder {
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

    pub fn status(mut self, value: BotStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotsListPageSource`].
    pub fn build(self) -> Result<BotsListPageSource, BuildError> {
        Ok(BotsListPageSource {
            chain: self.chain,
            cursor: self.cursor,
            limit: self.limit,
            source_type: self.source_type,
            status: self.status,
        })
    }
}
