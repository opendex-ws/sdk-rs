pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenHolderFilterBundlers {
    /// Inclusive upper bound. Omit it for no upper bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    /// Inclusive lower bound. Omit it for no lower bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
}

impl TokenHolderFilterBundlers {
    pub fn builder() -> TokenHolderFilterBundlersBuilder {
        <TokenHolderFilterBundlersBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenHolderFilterBundlersBuilder {
    max: Option<i64>,
    min: Option<i64>,
}

impl TokenHolderFilterBundlersBuilder {
    pub fn max(mut self, value: i64) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: i64) -> Self {
        self.min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenHolderFilterBundlers`].
    pub fn build(self) -> Result<TokenHolderFilterBundlers, BuildError> {
        Ok(TokenHolderFilterBundlers {
            max: self.max,
            min: self.min,
        })
    }
}
