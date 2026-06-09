pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SearchResponse {
    #[serde(default)]
    pub data: Vec<ScannerSearchResult>,
}

impl SearchResponse {
    pub fn builder() -> SearchResponseBuilder {
        <SearchResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SearchResponseBuilder {
    data: Option<Vec<ScannerSearchResult>>,
}

impl SearchResponseBuilder {
    pub fn data(mut self, value: Vec<ScannerSearchResult>) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SearchResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](SearchResponseBuilder::data)
    pub fn build(self) -> Result<SearchResponse, BuildError> {
        Ok(SearchResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
