pub use crate::prelude::*;

/// Response containing page metadata and optional scanner search or lookup results.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SearchPageResponse {
    /// Page metadata, including source failures for sources that were unavailable or returned an error.
    pub meta: PageMeta,
    /// Tokens matching the search, or `null` when no search was requested or the source failed. A match-free search returns an empty list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<ScannerListResponse>,
}

impl SearchPageResponse {
    pub fn builder() -> SearchPageResponseBuilder {
        <SearchPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SearchPageResponseBuilder {
    meta: Option<PageMeta>,
    results: Option<ScannerListResponse>,
}

impl SearchPageResponseBuilder {
    pub fn meta(mut self, value: PageMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn results(mut self, value: ScannerListResponse) -> Self {
        self.results = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SearchPageResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`meta`](SearchPageResponseBuilder::meta)
    pub fn build(self) -> Result<SearchPageResponse, BuildError> {
        Ok(SearchPageResponse {
            meta: self.meta.ok_or_else(|| BuildError::missing_field("meta"))?,
            results: self.results,
        })
    }
}
