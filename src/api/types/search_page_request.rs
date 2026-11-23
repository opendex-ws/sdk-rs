pub use crate::prelude::*;

/// Configuration for the search page. Set `sources.results` to search tokens by text or retrieve tokens by chain and address.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SearchPageRequest {
    /// Configuration for the optional search-results source. Omit this property, or omit or set `results` to `null`, to return `results: null` without running a search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<SearchPageSources>,
}

impl SearchPageRequest {
    pub fn builder() -> SearchPageRequestBuilder {
        <SearchPageRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SearchPageRequestBuilder {
    sources: Option<SearchPageSources>,
}

impl SearchPageRequestBuilder {
    pub fn sources(mut self, value: SearchPageSources) -> Self {
        self.sources = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SearchPageRequest`].
    pub fn build(self) -> Result<SearchPageRequest, BuildError> {
        Ok(SearchPageRequest {
            sources: self.sources,
        })
    }
}
