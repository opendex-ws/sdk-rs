pub use crate::prelude::*;

/// Optional pagination and source-name filtering parameters for a watchlist source catalog query.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WatchlistSourcesPageSource {
    /// Page to fetch. Omit it for the first page. Catalogs return up to 15 sources per page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Only return sources whose name contains this text, ignoring case. Omit it or leave it blank for all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
}

impl WatchlistSourcesPageSource {
    pub fn builder() -> WatchlistSourcesPageSourceBuilder {
        <WatchlistSourcesPageSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourcesPageSourceBuilder {
    cursor: Option<String>,
    search: Option<String>,
}

impl WatchlistSourcesPageSourceBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourcesPageSource`].
    pub fn build(self) -> Result<WatchlistSourcesPageSource, BuildError> {
        Ok(WatchlistSourcesPageSource {
            cursor: self.cursor,
            search: self.search,
        })
    }
}
