pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenFilterCallCount {
    /// Inclusive upper bound. Omit it for no upper bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    /// Inclusive lower bound. Omit it for no lower bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
}

impl TokenFilterCallCount {
    pub fn builder() -> TokenFilterCallCountBuilder {
        <TokenFilterCallCountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenFilterCallCountBuilder {
    max: Option<i64>,
    min: Option<i64>,
}

impl TokenFilterCallCountBuilder {
    pub fn max(mut self, value: i64) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: i64) -> Self {
        self.min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenFilterCallCount`].
    pub fn build(self) -> Result<TokenFilterCallCount, BuildError> {
        Ok(TokenFilterCallCount {
            max: self.max,
            min: self.min,
        })
    }
}
