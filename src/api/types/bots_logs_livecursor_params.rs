pub use crate::prelude::*;

/// Parameters for the authenticated `bots:logs` subscription, including filters for log category, chain, source family, and result status, plus pagination cursors and page size. Omitted filters match all values. `limit` defaults to 20 and values must be from 1 through 100.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotsLogsLivecursorParams {
    /// Return only logs in this category. Omit it for every category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<BotsLogsLivecursorParamsCategory>,
    /// Return only logs from this chain. Omit it for every chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<BotsLogsLivecursorParamsChain>,
    /// End of the window. Omit it to start from the newest logs.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Maximum log entries per page. Defaults to 20 and is capped at 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Return only logs from bots following this kind of source. Omit it for every kind.
    #[serde(rename = "sourceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<BotsLogsLivecursorParamsSourceType>,
    /// Start of the window. Omit it for a live subscription; setting it selects a fixed window and requires `endCursor` too.
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
    /// Return only logs with this outcome. Omit it for both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<BotsLogsLivecursorParamsStatus>,
}

impl BotsLogsLivecursorParams {
    pub fn builder() -> BotsLogsLivecursorParamsBuilder {
        <BotsLogsLivecursorParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsLogsLivecursorParamsBuilder {
    category: Option<BotsLogsLivecursorParamsCategory>,
    chain: Option<BotsLogsLivecursorParamsChain>,
    end_cursor: Option<String>,
    limit: Option<i64>,
    source_type: Option<BotsLogsLivecursorParamsSourceType>,
    start_cursor: Option<String>,
    status: Option<BotsLogsLivecursorParamsStatus>,
}

impl BotsLogsLivecursorParamsBuilder {
    pub fn category(mut self, value: BotsLogsLivecursorParamsCategory) -> Self {
        self.category = Some(value);
        self
    }

    pub fn chain(mut self, value: BotsLogsLivecursorParamsChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn source_type(mut self, value: BotsLogsLivecursorParamsSourceType) -> Self {
        self.source_type = Some(value);
        self
    }

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    pub fn status(mut self, value: BotsLogsLivecursorParamsStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotsLogsLivecursorParams`].
    pub fn build(self) -> Result<BotsLogsLivecursorParams, BuildError> {
        Ok(BotsLogsLivecursorParams {
            category: self.category,
            chain: self.chain,
            end_cursor: self.end_cursor,
            limit: self.limit,
            source_type: self.source_type,
            start_cursor: self.start_cursor,
            status: self.status,
        })
    }
}
