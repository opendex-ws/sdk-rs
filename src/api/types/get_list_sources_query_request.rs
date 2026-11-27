pub use crate::prelude::*;

/// Query parameters for get_list_sources
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetListSourcesQueryRequest {
    /// Cursor from a previous page. Omit it for the first page. Each page holds 15 sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Case-insensitive substring of the name to match. Omit it for no filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
}

impl GetListSourcesQueryRequest {
    pub fn builder() -> GetListSourcesQueryRequestBuilder {
        <GetListSourcesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetListSourcesQueryRequestBuilder {
    cursor: Option<String>,
    search: Option<String>,
}

impl GetListSourcesQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetListSourcesQueryRequest`].
    pub fn build(self) -> Result<GetListSourcesQueryRequest, BuildError> {
        Ok(GetListSourcesQueryRequest {
            cursor: self.cursor,
            search: self.search,
        })
    }
}

