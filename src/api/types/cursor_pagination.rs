pub use crate::prelude::*;

/// Pagination cursors for the returned REST page or livecursor window. Treat each cursor as opaque: `cursor` identifies the current page or window tail, while `nextCursor` and `prevCursor`, when present, identify the adjacent pages.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CursorPagination {
    /// Cursor for the page returned. For a livecursor snapshot, pass it as the subscription's `endCursor`.
    pub cursor: String,
    /// Cursor for the next page, absent when there is none.
    #[serde(rename = "nextCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// Cursor for the previous page, absent when there is none.
    #[serde(rename = "prevCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev_cursor: Option<String>,
}

impl CursorPagination {
    pub fn builder() -> CursorPaginationBuilder {
        <CursorPaginationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CursorPaginationBuilder {
    cursor: Option<String>,
    next_cursor: Option<String>,
    prev_cursor: Option<String>,
}

impl CursorPaginationBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    pub fn prev_cursor(mut self, value: impl Into<String>) -> Self {
        self.prev_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CursorPagination`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor`](CursorPaginationBuilder::cursor)
    pub fn build(self) -> Result<CursorPagination, BuildError> {
        Ok(CursorPagination {
            cursor: self
                .cursor
                .ok_or_else(|| BuildError::missing_field("cursor"))?,
            next_cursor: self.next_cursor,
            prev_cursor: self.prev_cursor,
        })
    }
}
