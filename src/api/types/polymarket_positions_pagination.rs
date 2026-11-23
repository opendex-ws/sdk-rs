pub use crate::prelude::*;

/// Paging of a positions page.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketPositionsPagination {
    pub has_more: bool,
    pub limit: i64,
    /// Send as `cursor` for the next page. Null on the last page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    pub offset: i64,
}

impl PolymarketPositionsPagination {
    pub fn builder() -> PolymarketPositionsPaginationBuilder {
        <PolymarketPositionsPaginationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketPositionsPaginationBuilder {
    has_more: Option<bool>,
    limit: Option<i64>,
    next_cursor: Option<String>,
    offset: Option<i64>,
}

impl PolymarketPositionsPaginationBuilder {
    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PolymarketPositionsPagination`].
    /// This method will fail if any of the following fields are not set:
    /// - [`has_more`](PolymarketPositionsPaginationBuilder::has_more)
    /// - [`limit`](PolymarketPositionsPaginationBuilder::limit)
    /// - [`offset`](PolymarketPositionsPaginationBuilder::offset)
    pub fn build(self) -> Result<PolymarketPositionsPagination, BuildError> {
        Ok(PolymarketPositionsPagination {
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
            limit: self
                .limit
                .ok_or_else(|| BuildError::missing_field("limit"))?,
            next_cursor: self.next_cursor,
            offset: self
                .offset
                .ok_or_else(|| BuildError::missing_field("offset"))?,
        })
    }
}
