pub use crate::prelude::*;

/// Query parameters for token_dev_tokens
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenDevTokensQueryRequest {
    /// Cursor from a previous page. Omit it for the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl TokenDevTokensQueryRequest {
    pub fn builder() -> TokenDevTokensQueryRequestBuilder {
        <TokenDevTokensQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenDevTokensQueryRequestBuilder {
    cursor: Option<String>,
}

impl TokenDevTokensQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenDevTokensQueryRequest`].
    pub fn build(self) -> Result<TokenDevTokensQueryRequest, BuildError> {
        Ok(TokenDevTokensQueryRequest {
            cursor: self.cursor,
        })
    }
}

