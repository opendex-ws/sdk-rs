pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenHolderFilterTraderPct {
    /// Inclusive upper bound. Omit it for no upper bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max: Option<f64>,
    /// Inclusive lower bound. Omit it for no lower bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min: Option<f64>,
}

impl TokenHolderFilterTraderPct {
    pub fn builder() -> TokenHolderFilterTraderPctBuilder {
        <TokenHolderFilterTraderPctBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenHolderFilterTraderPctBuilder {
    max: Option<f64>,
    min: Option<f64>,
}

impl TokenHolderFilterTraderPctBuilder {
    pub fn max(mut self, value: f64) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: f64) -> Self {
        self.min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenHolderFilterTraderPct`].
    pub fn build(self) -> Result<TokenHolderFilterTraderPct, BuildError> {
        Ok(TokenHolderFilterTraderPct {
            max: self.max,
            min: self.min,
        })
    }
}
