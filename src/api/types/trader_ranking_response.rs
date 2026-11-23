pub use crate::prelude::*;

/// Cursor-paginated trader ranking results. The response contains up to 30 ranking entries and opaque cursors for navigating adjacent pages.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TraderRankingResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Ranked traders on this page.
    pub items: Vec<TraderRankItem>,
}

impl TraderRankingResponse {
    pub fn builder() -> TraderRankingResponseBuilder {
        <TraderRankingResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderRankingResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    items: Option<Vec<TraderRankItem>>,
}

impl TraderRankingResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<TraderRankItem>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TraderRankingResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](TraderRankingResponseBuilder::cursor_pagination_fields)
    /// - [`items`](TraderRankingResponseBuilder::items)
    pub fn build(self) -> Result<TraderRankingResponse, BuildError> {
        Ok(TraderRankingResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
