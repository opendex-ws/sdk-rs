pub use crate::prelude::*;

/// Query parameters for token_holders
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenHoldersQueryRequest {
    /// Cursor from a previous page. Omit it for the first page. Each page holds 50 holders.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl TokenHoldersQueryRequest {
    pub fn builder() -> TokenHoldersQueryRequestBuilder {
        <TokenHoldersQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenHoldersQueryRequestBuilder {
    cursor: Option<String>,
}

impl TokenHoldersQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenHoldersQueryRequest`].
    pub fn build(self) -> Result<TokenHoldersQueryRequest, BuildError> {
        Ok(TokenHoldersQueryRequest {
            cursor: self.cursor,
        })
    }
}

