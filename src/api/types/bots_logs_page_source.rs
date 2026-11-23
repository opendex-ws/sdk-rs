pub use crate::prelude::*;

/// Optional pagination and filters for retrieving the authenticated user's global bot logs in a bots-page request. Null or omitted filters are not applied; a `null` or omitted limit defaults to 20.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotsLogsPageSource {
    /// Only return logs in this category. Omit it for all. Pairing `SOURCE_EVENT` with `status: ERROR` returns nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<BotLogCategory>,
    /// Only return logs for this chain. Omit it for all. Configuration entries have no chain and drop out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Page to fetch. Omit it to start at the newest logs, which are ordered newest first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Maximum log entries in the page. Defaults to 20 and must be 1 to 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Only return logs from this source family. `CALLER` covers call and algo bots. Omit it for every family.
    #[serde(rename = "sourceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<CallerSource>,
    /// Only return logs with this outcome. Omit it for both. `SOURCE_EVENT` entries are always `SUCCESS`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<BotLogStatus>,
}

impl BotsLogsPageSource {
    pub fn builder() -> BotsLogsPageSourceBuilder {
        <BotsLogsPageSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsLogsPageSourceBuilder {
    category: Option<BotLogCategory>,
    chain: Option<Chain>,
    cursor: Option<String>,
    limit: Option<i64>,
    source_type: Option<CallerSource>,
    status: Option<BotLogStatus>,
}

impl BotsLogsPageSourceBuilder {
    pub fn category(mut self, value: BotLogCategory) -> Self {
        self.category = Some(value);
        self
    }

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

    pub fn status(mut self, value: BotLogStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotsLogsPageSource`].
    pub fn build(self) -> Result<BotsLogsPageSource, BuildError> {
        Ok(BotsLogsPageSource {
            category: self.category,
            chain: self.chain,
            cursor: self.cursor,
            limit: self.limit,
            source_type: self.source_type,
            status: self.status,
        })
    }
}
