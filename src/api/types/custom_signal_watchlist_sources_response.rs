pub use crate::prelude::*;

/// Up to 15 callers from the requested integration, newest creation time first, then descending caller ID.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CustomSignalWatchlistSourcesResponse {
    /// Cursor supplied in this request, or an empty string for the first page.
    pub cursor: String,
    /// Cursor for the next page. Absent when there are no more callers. Reuse it with the same organization, integration, and normalized search.
    #[serde(rename = "nextCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// Callers from this integration, or an empty array when no callers match.
    pub sources: Vec<CustomSignalWatchlistSourceItem>,
}

impl CustomSignalWatchlistSourcesResponse {
    pub fn builder() -> CustomSignalWatchlistSourcesResponseBuilder {
        <CustomSignalWatchlistSourcesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalWatchlistSourcesResponseBuilder {
    cursor: Option<String>,
    next_cursor: Option<String>,
    sources: Option<Vec<CustomSignalWatchlistSourceItem>>,
}

impl CustomSignalWatchlistSourcesResponseBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    pub fn sources(mut self, value: Vec<CustomSignalWatchlistSourceItem>) -> Self {
        self.sources = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalWatchlistSourcesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor`](CustomSignalWatchlistSourcesResponseBuilder::cursor)
    /// - [`sources`](CustomSignalWatchlistSourcesResponseBuilder::sources)
    pub fn build(self) -> Result<CustomSignalWatchlistSourcesResponse, BuildError> {
        Ok(CustomSignalWatchlistSourcesResponse {
            cursor: self
                .cursor
                .ok_or_else(|| BuildError::missing_field("cursor"))?,
            next_cursor: self.next_cursor,
            sources: self
                .sources
                .ok_or_else(|| BuildError::missing_field("sources"))?,
        })
    }
}
