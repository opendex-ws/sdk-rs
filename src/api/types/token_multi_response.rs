pub use crate::prelude::*;

/// Response containing token snapshots for a multi-token lookup.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenMultiResponse {
    /// Token snapshots returned by the lookup.
    pub tokens: Vec<TokenSnapshot>,
}

impl TokenMultiResponse {
    pub fn builder() -> TokenMultiResponseBuilder {
        <TokenMultiResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMultiResponseBuilder {
    tokens: Option<Vec<TokenSnapshot>>,
}

impl TokenMultiResponseBuilder {
    pub fn tokens(mut self, value: Vec<TokenSnapshot>) -> Self {
        self.tokens = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMultiResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tokens`](TokenMultiResponseBuilder::tokens)
    pub fn build(self) -> Result<TokenMultiResponse, BuildError> {
        Ok(TokenMultiResponse {
            tokens: self
                .tokens
                .ok_or_else(|| BuildError::missing_field("tokens"))?,
        })
    }
}
