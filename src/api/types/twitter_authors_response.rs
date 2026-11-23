pub use crate::prelude::*;

/// A page of tracked X authors with opaque cursor-pagination metadata. Use `nextCursor` or `prevCursor` unchanged to request an adjacent page; these fields are omitted when no such page exists.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterAuthorsResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Tracked authors on this page, at most 20.
    pub authors: Vec<TwitterAuthor>,
    /// Total number of items across every page for the same filters.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
}

impl TwitterAuthorsResponse {
    pub fn builder() -> TwitterAuthorsResponseBuilder {
        <TwitterAuthorsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterAuthorsResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    authors: Option<Vec<TwitterAuthor>>,
    total_count: Option<i64>,
}

impl TwitterAuthorsResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn authors(mut self, value: Vec<TwitterAuthor>) -> Self {
        self.authors = Some(value);
        self
    }

    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TwitterAuthorsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](TwitterAuthorsResponseBuilder::cursor_pagination_fields)
    /// - [`authors`](TwitterAuthorsResponseBuilder::authors)
    pub fn build(self) -> Result<TwitterAuthorsResponse, BuildError> {
        Ok(TwitterAuthorsResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            authors: self
                .authors
                .ok_or_else(|| BuildError::missing_field("authors"))?,
            total_count: self.total_count,
        })
    }
}
