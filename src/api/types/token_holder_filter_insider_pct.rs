pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenHolderFilterInsiderPct {
    /// Inclusive upper bound. Omit it for no upper bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max: Option<f64>,
    /// Inclusive lower bound. Omit it for no lower bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min: Option<f64>,
}

impl TokenHolderFilterInsiderPct {
    pub fn builder() -> TokenHolderFilterInsiderPctBuilder {
        <TokenHolderFilterInsiderPctBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenHolderFilterInsiderPctBuilder {
    max: Option<f64>,
    min: Option<f64>,
}

impl TokenHolderFilterInsiderPctBuilder {
    pub fn max(mut self, value: f64) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: f64) -> Self {
        self.min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenHolderFilterInsiderPct`].
    pub fn build(self) -> Result<TokenHolderFilterInsiderPct, BuildError> {
        Ok(TokenHolderFilterInsiderPct {
            max: self.max,
            min: self.min,
        })
    }
}
