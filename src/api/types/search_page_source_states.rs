pub use crate::prelude::*;

/// State of the results source for a `page:search` WebSocket subscription.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct SearchPageSourceStates {
    /// Descriptor for the `page:search` results source, identifying its `scanner:lookup` subscription and window. If omitted or `null`, the source descriptor is unavailable; this does not mean that the search returned no matches. In a `subscribed` acknowledgement, check `sourceFailures.results` for the failure reason. A successful replacement returns the new descriptor in `source_updated.state` and clears the stored results-source failure.
    pub results: Option<PageSourceDescriptor>,
}

impl SearchPageSourceStates {
    pub fn builder() -> SearchPageSourceStatesBuilder {
        <SearchPageSourceStatesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SearchPageSourceStatesBuilder {
    results: Option<PageSourceDescriptor>,
}

impl SearchPageSourceStatesBuilder {
    pub fn results(mut self, value: PageSourceDescriptor) -> Self {
        self.results = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SearchPageSourceStates`].
    pub fn build(self) -> Result<SearchPageSourceStates, BuildError> {
        Ok(SearchPageSourceStates {
            results: self.results,
        })
    }
}
