pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenMarketFilterAgeHours {
    /// Inclusive upper bound. Omit it for no upper bound. A negative value counts as zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max: Option<f64>,
    /// Inclusive lower bound. Omit it for no lower bound. A negative value counts as zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min: Option<f64>,
}

impl TokenMarketFilterAgeHours {
    pub fn builder() -> TokenMarketFilterAgeHoursBuilder {
        <TokenMarketFilterAgeHoursBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketFilterAgeHoursBuilder {
    max: Option<f64>,
    min: Option<f64>,
}

impl TokenMarketFilterAgeHoursBuilder {
    pub fn max(mut self, value: f64) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: f64) -> Self {
        self.min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketFilterAgeHours`].
    pub fn build(self) -> Result<TokenMarketFilterAgeHours, BuildError> {
        Ok(TokenMarketFilterAgeHours {
            max: self.max,
            min: self.min,
        })
    }
}
