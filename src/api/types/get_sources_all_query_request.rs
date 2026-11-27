pub use crate::prelude::*;

/// Query parameters for get_sources_all
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetSourcesAllQueryRequest {
    /// Cursor from a previous page. Omit it for the first page. Each page holds 15 sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Case-insensitive substring of the name to match. Omit it for no filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
}

impl GetSourcesAllQueryRequest {
    pub fn builder() -> GetSourcesAllQueryRequestBuilder {
        <GetSourcesAllQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetSourcesAllQueryRequestBuilder {
    cursor: Option<String>,
    search: Option<String>,
}

impl GetSourcesAllQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetSourcesAllQueryRequest`].
    pub fn build(self) -> Result<GetSourcesAllQueryRequest, BuildError> {
        Ok(GetSourcesAllQueryRequest {
            cursor: self.cursor,
            search: self.search,
        })
    }
}

