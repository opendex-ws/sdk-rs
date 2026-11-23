pub use crate::prelude::*;

/// Optional parameters for filtering and cursor-based pagination of watchlist source catalogs.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WatchlistSourcesLivecursorParams {
    /// End of the window. Omit it to start at the beginning. Required when `startCursor` is set.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Search text, matched as a literal case-insensitive substring of source names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    /// Start of the window. Omit it for a live subscription; setting it selects a fixed window and requires `endCursor` too.
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
}

impl WatchlistSourcesLivecursorParams {
    pub fn builder() -> WatchlistSourcesLivecursorParamsBuilder {
        <WatchlistSourcesLivecursorParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourcesLivecursorParamsBuilder {
    end_cursor: Option<String>,
    search: Option<String>,
    start_cursor: Option<String>,
}

impl WatchlistSourcesLivecursorParamsBuilder {
    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourcesLivecursorParams`].
    pub fn build(self) -> Result<WatchlistSourcesLivecursorParams, BuildError> {
        Ok(WatchlistSourcesLivecursorParams {
            end_cursor: self.end_cursor,
            search: self.search,
            start_cursor: self.start_cursor,
        })
    }
}
