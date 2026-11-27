pub use crate::prelude::*;

/// Query parameters for bots_get_logs
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotsGetLogsQueryRequest {
    /// Maximum log entries in the page. Defaults to 20 and is capped at 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Cursor from a previous page. Omit it for the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl BotsGetLogsQueryRequest {
    pub fn builder() -> BotsGetLogsQueryRequestBuilder {
        <BotsGetLogsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsGetLogsQueryRequestBuilder {
    limit: Option<i64>,
    cursor: Option<String>,
}

impl BotsGetLogsQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BotsGetLogsQueryRequest`].
    pub fn build(self) -> Result<BotsGetLogsQueryRequest, BuildError> {
        Ok(BotsGetLogsQueryRequest {
            limit: self.limit,
            cursor: self.cursor,
        })
    }
}

