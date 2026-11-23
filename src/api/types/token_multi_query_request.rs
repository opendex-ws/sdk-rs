pub use crate::prelude::*;

/// Query parameters for token_multi
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenMultiQueryRequest {
    /// Repeat this parameter to look up exact tokens or pairs, as `lookup=CHAIN:ADDRESS`. Up to 20 are allowed. Lookups that resolve to nothing are left out.
    pub lookup: Vec<Option<TokenMultiLookupKey>>,
}

impl TokenMultiQueryRequest {
    pub fn builder() -> TokenMultiQueryRequestBuilder {
        <TokenMultiQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMultiQueryRequestBuilder {
    lookup: Option<Vec<Option<TokenMultiLookupKey>>>,
}

impl TokenMultiQueryRequestBuilder {
    pub fn lookup(mut self, value: Vec<Option<TokenMultiLookupKey>>) -> Self {
        self.lookup = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMultiQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`lookup`](TokenMultiQueryRequestBuilder::lookup)
    pub fn build(self) -> Result<TokenMultiQueryRequest, BuildError> {
        Ok(TokenMultiQueryRequest {
            lookup: self
                .lookup
                .ok_or_else(|| BuildError::missing_field("lookup"))?,
        })
    }
}
