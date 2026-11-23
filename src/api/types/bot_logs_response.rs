pub use crate::prelude::*;

/// Cursor-paginated response containing bot log entries and pagination fields.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotLogsResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Log entries on this page, newest first.
    pub logs: Vec<BotLog>,
    /// Total number of items across every page for the same filters.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
}

impl BotLogsResponse {
    pub fn builder() -> BotLogsResponseBuilder {
        <BotLogsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotLogsResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    logs: Option<Vec<BotLog>>,
    total_count: Option<i64>,
}

impl BotLogsResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn logs(mut self, value: Vec<BotLog>) -> Self {
        self.logs = Some(value);
        self
    }

    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotLogsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](BotLogsResponseBuilder::cursor_pagination_fields)
    /// - [`logs`](BotLogsResponseBuilder::logs)
    pub fn build(self) -> Result<BotLogsResponse, BuildError> {
        Ok(BotLogsResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            logs: self.logs.ok_or_else(|| BuildError::missing_field("logs"))?,
            total_count: self.total_count,
        })
    }
}
