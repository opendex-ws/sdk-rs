pub use crate::prelude::*;

/// Optional configuration for obtaining search-page results.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SearchPageSources {
    /// Search to run. Omit it or set it to `null` to skip searching, which returns `results: null`. Use `query` or `lookup`, never both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<SearchPageSource>,
}

impl SearchPageSources {
    pub fn builder() -> SearchPageSourcesBuilder {
        <SearchPageSourcesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SearchPageSourcesBuilder {
    results: Option<SearchPageSource>,
}

impl SearchPageSourcesBuilder {
    pub fn results(mut self, value: SearchPageSource) -> Self {
        self.results = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SearchPageSources`].
    pub fn build(self) -> Result<SearchPageSources, BuildError> {
        Ok(SearchPageSources {
            results: self.results,
        })
    }
}
