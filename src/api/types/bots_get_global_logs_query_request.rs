pub use crate::prelude::*;

/// Query parameters for bots_get_global_logs
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotsGetGlobalLogsQueryRequest {
    /// Maximum log entries in the page. Defaults to 20.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Cursor from a previous page. Omit it for the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Only return rows from this source family. Omit it to include every family.
    #[serde(rename = "sourceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<CallerSource>,
    /// Only return logs for this chain. Omit it to include every chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Only return logs in this category. Omit it to include every category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<BotLogCategory>,
    /// Only return logs with this outcome. Omit it to include both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<BotLogStatus>,
}

impl BotsGetGlobalLogsQueryRequest {
    pub fn builder() -> BotsGetGlobalLogsQueryRequestBuilder {
        <BotsGetGlobalLogsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsGetGlobalLogsQueryRequestBuilder {
    limit: Option<i64>,
    cursor: Option<String>,
    source_type: Option<CallerSource>,
    chain: Option<Chain>,
    category: Option<BotLogCategory>,
    status: Option<BotLogStatus>,
}

impl BotsGetGlobalLogsQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn source_type(mut self, value: CallerSource) -> Self {
        self.source_type = Some(value);
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn category(mut self, value: BotLogCategory) -> Self {
        self.category = Some(value);
        self
    }

    pub fn status(mut self, value: BotLogStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotsGetGlobalLogsQueryRequest`].
    pub fn build(self) -> Result<BotsGetGlobalLogsQueryRequest, BuildError> {
        Ok(BotsGetGlobalLogsQueryRequest {
            limit: self.limit,
            cursor: self.cursor,
            source_type: self.source_type,
            chain: self.chain,
            category: self.category,
            status: self.status,
        })
    }
}

