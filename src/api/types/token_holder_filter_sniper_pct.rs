pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenHolderFilterSniperPct {
    /// Inclusive upper bound. Omit it for no upper bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max: Option<f64>,
    /// Inclusive lower bound. Omit it for no lower bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min: Option<f64>,
}

impl TokenHolderFilterSniperPct {
    pub fn builder() -> TokenHolderFilterSniperPctBuilder {
        <TokenHolderFilterSniperPctBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenHolderFilterSniperPctBuilder {
    max: Option<f64>,
    min: Option<f64>,
}

impl TokenHolderFilterSniperPctBuilder {
    pub fn max(mut self, value: f64) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: f64) -> Self {
        self.min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenHolderFilterSniperPct`].
    pub fn build(self) -> Result<TokenHolderFilterSniperPct, BuildError> {
        Ok(TokenHolderFilterSniperPct {
            max: self.max,
            min: self.min,
        })
    }
}
