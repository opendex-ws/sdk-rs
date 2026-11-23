pub use crate::prelude::*;

/// Optional parameters for paginating bot log entries.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotLogsLivecursorParams {
    /// End of the window. Omit it to start from the newest logs.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Maximum log entries per page. Defaults to 20 and is capped at 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Start of the window. Omit it for a live subscription; setting it selects a fixed window and requires `endCursor` too.
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
}

impl BotLogsLivecursorParams {
    pub fn builder() -> BotLogsLivecursorParamsBuilder {
        <BotLogsLivecursorParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotLogsLivecursorParamsBuilder {
    end_cursor: Option<String>,
    limit: Option<i64>,
    start_cursor: Option<String>,
}

impl BotLogsLivecursorParamsBuilder {
    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BotLogsLivecursorParams`].
    pub fn build(self) -> Result<BotLogsLivecursorParams, BuildError> {
        Ok(BotLogsLivecursorParams {
            end_cursor: self.end_cursor,
            limit: self.limit,
            start_cursor: self.start_cursor,
        })
    }
}
