pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenActivityWindowFilterSells {
    /// Inclusive upper bound. Omit it for no upper bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    /// Inclusive lower bound. Omit it for no lower bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
}

impl TokenActivityWindowFilterSells {
    pub fn builder() -> TokenActivityWindowFilterSellsBuilder {
        <TokenActivityWindowFilterSellsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenActivityWindowFilterSellsBuilder {
    max: Option<i64>,
    min: Option<i64>,
}

impl TokenActivityWindowFilterSellsBuilder {
    pub fn max(mut self, value: i64) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: i64) -> Self {
        self.min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenActivityWindowFilterSells`].
    pub fn build(self) -> Result<TokenActivityWindowFilterSells, BuildError> {
        Ok(TokenActivityWindowFilterSells {
            max: self.max,
            min: self.min,
        })
    }
}
