pub use crate::prelude::*;

/// Cursor-paginated list of auto-buy and copy-trade bots owned by the authenticated user in the current organization.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotsResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Bot records returned for the current page.
    pub bots: Vec<Bot>,
    /// Total active bots matching source type and chain, regardless of the status filter.
    #[serde(rename = "totalActiveCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_active_count: Option<i64>,
    /// Total bots matching status, source type, and chain.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
    /// Total paused bots matching source type and chain, regardless of the status filter.
    #[serde(rename = "totalPausedCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_paused_count: Option<i64>,
}

impl BotsResponse {
    pub fn builder() -> BotsResponseBuilder {
        <BotsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    bots: Option<Vec<Bot>>,
    total_active_count: Option<i64>,
    total_count: Option<i64>,
    total_paused_count: Option<i64>,
}

impl BotsResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn bots(mut self, value: Vec<Bot>) -> Self {
        self.bots = Some(value);
        self
    }

    pub fn total_active_count(mut self, value: i64) -> Self {
        self.total_active_count = Some(value);
        self
    }

    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
        self
    }

    pub fn total_paused_count(mut self, value: i64) -> Self {
        self.total_paused_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](BotsResponseBuilder::cursor_pagination_fields)
    /// - [`bots`](BotsResponseBuilder::bots)
    pub fn build(self) -> Result<BotsResponse, BuildError> {
        Ok(BotsResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            bots: self.bots.ok_or_else(|| BuildError::missing_field("bots"))?,
            total_active_count: self.total_active_count,
            total_count: self.total_count,
            total_paused_count: self.total_paused_count,
        })
    }
}
