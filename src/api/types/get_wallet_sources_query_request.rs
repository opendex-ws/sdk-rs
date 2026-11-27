pub use crate::prelude::*;

/// Query parameters for get_wallet_sources
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetWalletSourcesQueryRequest {
    /// Cursor from a previous page. Omit it for the first page. Each page holds 15 sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Case-insensitive substring of the name to match. Omit it for no filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
}

impl GetWalletSourcesQueryRequest {
    pub fn builder() -> GetWalletSourcesQueryRequestBuilder {
        <GetWalletSourcesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetWalletSourcesQueryRequestBuilder {
    cursor: Option<String>,
    search: Option<String>,
}

impl GetWalletSourcesQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetWalletSourcesQueryRequest`].
    pub fn build(self) -> Result<GetWalletSourcesQueryRequest, BuildError> {
        Ok(GetWalletSourcesQueryRequest {
            cursor: self.cursor,
            search: self.search,
        })
    }
}

