pub use crate::prelude::*;

/// Query parameters for token_calls
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenCallsQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl TokenCallsQueryRequest {
    pub fn builder() -> TokenCallsQueryRequestBuilder {
        <TokenCallsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenCallsQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl TokenCallsQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenCallsQueryRequest`].
    pub fn build(self) -> Result<TokenCallsQueryRequest, BuildError> {
        Ok(TokenCallsQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
