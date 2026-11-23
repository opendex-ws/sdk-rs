pub use crate::prelude::*;

/// Query parameters for batch lookup of token snapshots by chain-qualified token or pair address.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenMultiQuery {
    /// Optional array of chain-and-address keys identifying the tokens to look up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookup: Option<Vec<TokenMultiLookupKey>>,
}

impl TokenMultiQuery {
    pub fn builder() -> TokenMultiQueryBuilder {
        <TokenMultiQueryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMultiQueryBuilder {
    lookup: Option<Vec<TokenMultiLookupKey>>,
}

impl TokenMultiQueryBuilder {
    pub fn lookup(mut self, value: Vec<TokenMultiLookupKey>) -> Self {
        self.lookup = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMultiQuery`].
    pub fn build(self) -> Result<TokenMultiQuery, BuildError> {
        Ok(TokenMultiQuery {
            lookup: self.lookup,
        })
    }
}
