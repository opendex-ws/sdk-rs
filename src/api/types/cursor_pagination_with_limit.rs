pub use crate::prelude::*;

/// Pagination parameters with a non-negative limit on the number of items in a page.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CursorPaginationWithLimit {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Maximum items in the page. Defaults to 50 and is capped at 100.
    pub limit: i64,
}

impl CursorPaginationWithLimit {
    pub fn builder() -> CursorPaginationWithLimitBuilder {
        <CursorPaginationWithLimitBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CursorPaginationWithLimitBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    limit: Option<i64>,
}

impl CursorPaginationWithLimitBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CursorPaginationWithLimit`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](CursorPaginationWithLimitBuilder::cursor_pagination_fields)
    /// - [`limit`](CursorPaginationWithLimitBuilder::limit)
    pub fn build(self) -> Result<CursorPaginationWithLimit, BuildError> {
        Ok(CursorPaginationWithLimit {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            limit: self
                .limit
                .ok_or_else(|| BuildError::missing_field("limit"))?,
        })
    }
}
