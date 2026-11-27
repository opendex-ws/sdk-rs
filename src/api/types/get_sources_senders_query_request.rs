pub use crate::prelude::*;

/// Query parameters for get_sources_senders
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetSourcesSendersQueryRequest {
    /// Case-insensitive substring of the sender name to match. Omit it for no filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
}

impl GetSourcesSendersQueryRequest {
    pub fn builder() -> GetSourcesSendersQueryRequestBuilder {
        <GetSourcesSendersQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetSourcesSendersQueryRequestBuilder {
    search: Option<String>,
}

impl GetSourcesSendersQueryRequestBuilder {
    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetSourcesSendersQueryRequest`].
    pub fn build(self) -> Result<GetSourcesSendersQueryRequest, BuildError> {
        Ok(GetSourcesSendersQueryRequest {
            search: self.search,
        })
    }
}

