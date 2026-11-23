pub use crate::prelude::*;

/// Forward-only pagination state for a Twitter events response. Use `nextCursor` as the next request's `cursor`; the field is omitted when no further page exists.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TwitterEventsPagination {
    /// Cursor for the page returned.
    pub cursor: String,
    /// Opaque cursor for the next page. The field is omitted, rather than returned as `null`, when this is the final page.
    #[serde(rename = "nextCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

impl TwitterEventsPagination {
    pub fn builder() -> TwitterEventsPaginationBuilder {
        <TwitterEventsPaginationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TwitterEventsPaginationBuilder {
    cursor: Option<String>,
    next_cursor: Option<String>,
}

impl TwitterEventsPaginationBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TwitterEventsPagination`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor`](TwitterEventsPaginationBuilder::cursor)
    pub fn build(self) -> Result<TwitterEventsPagination, BuildError> {
        Ok(TwitterEventsPagination {
            cursor: self
                .cursor
                .ok_or_else(|| BuildError::missing_field("cursor"))?,
            next_cursor: self.next_cursor,
        })
    }
}
