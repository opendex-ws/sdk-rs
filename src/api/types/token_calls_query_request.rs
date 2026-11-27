pub use crate::prelude::*;

/// Query parameters for token_calls
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenCallsQueryRequest {
    /// Cursor from a previous page. Omit it for the first page. Each page holds 20 calls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl TokenCallsQueryRequest {
    pub fn builder() -> TokenCallsQueryRequestBuilder {
        <TokenCallsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenCallsQueryRequestBuilder {
    cursor: Option<String>,
}

impl TokenCallsQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenCallsQueryRequest`].
    pub fn build(self) -> Result<TokenCallsQueryRequest, BuildError> {
        Ok(TokenCallsQueryRequest {
            cursor: self.cursor,
        })
    }
}

