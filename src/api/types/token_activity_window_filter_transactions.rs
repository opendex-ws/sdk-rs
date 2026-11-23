pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenActivityWindowFilterTransactions {
    /// Inclusive upper bound. Omit it for no upper bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    /// Inclusive lower bound. Omit it for no lower bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
}

impl TokenActivityWindowFilterTransactions {
    pub fn builder() -> TokenActivityWindowFilterTransactionsBuilder {
        <TokenActivityWindowFilterTransactionsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenActivityWindowFilterTransactionsBuilder {
    max: Option<i64>,
    min: Option<i64>,
}

impl TokenActivityWindowFilterTransactionsBuilder {
    pub fn max(mut self, value: i64) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: i64) -> Self {
        self.min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenActivityWindowFilterTransactions`].
    pub fn build(self) -> Result<TokenActivityWindowFilterTransactions, BuildError> {
        Ok(TokenActivityWindowFilterTransactions {
            max: self.max,
            min: self.min,
        })
    }
}
