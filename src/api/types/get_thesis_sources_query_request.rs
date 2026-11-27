pub use crate::prelude::*;

/// Query parameters for get_thesis_sources
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetThesisSourcesQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Optional case-insensitive substring to match against the source name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
}

impl GetThesisSourcesQueryRequest {
    pub fn builder() -> GetThesisSourcesQueryRequestBuilder {
        <GetThesisSourcesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetThesisSourcesQueryRequestBuilder {
    cursor: Option<String>,
    search: Option<String>,
}

impl GetThesisSourcesQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetThesisSourcesQueryRequest`].
    pub fn build(self) -> Result<GetThesisSourcesQueryRequest, BuildError> {
        Ok(GetThesisSourcesQueryRequest {
            cursor: self.cursor,
            search: self.search,
        })
    }
}

