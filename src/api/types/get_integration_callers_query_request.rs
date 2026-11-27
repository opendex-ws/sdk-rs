pub use crate::prelude::*;

/// Query parameters for get_integration_callers
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetIntegrationCallersQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Trimmed Unicode case-insensitive literal substring search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
}

impl GetIntegrationCallersQueryRequest {
    pub fn builder() -> GetIntegrationCallersQueryRequestBuilder {
        <GetIntegrationCallersQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetIntegrationCallersQueryRequestBuilder {
    cursor: Option<String>,
    search: Option<String>,
}

impl GetIntegrationCallersQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetIntegrationCallersQueryRequest`].
    pub fn build(self) -> Result<GetIntegrationCallersQueryRequest, BuildError> {
        Ok(GetIntegrationCallersQueryRequest {
            cursor: self.cursor,
            search: self.search,
        })
    }
}

