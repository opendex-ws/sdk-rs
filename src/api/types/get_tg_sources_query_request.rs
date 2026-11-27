pub use crate::prelude::*;

/// Query parameters for get_tg_sources
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetTgSourcesQueryRequest {
    /// Cursor from a previous page. Omit it for the first page. Each page holds 15 sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Case-insensitive substring of the chat name to match. Wildcards match literally. Omit it for no filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
}

impl GetTgSourcesQueryRequest {
    pub fn builder() -> GetTgSourcesQueryRequestBuilder {
        <GetTgSourcesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetTgSourcesQueryRequestBuilder {
    cursor: Option<String>,
    search: Option<String>,
}

impl GetTgSourcesQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetTgSourcesQueryRequest`].
    pub fn build(self) -> Result<GetTgSourcesQueryRequest, BuildError> {
        Ok(GetTgSourcesQueryRequest {
            cursor: self.cursor,
            search: self.search,
        })
    }
}

