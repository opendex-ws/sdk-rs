pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerTokensSubscriptionParamsCallCount {
    /// Inclusive upper bound. Omit it for no upper bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    /// Inclusive lower bound. Omit it for no lower bound.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
}

impl ScannerTokensSubscriptionParamsCallCount {
    pub fn builder() -> ScannerTokensSubscriptionParamsCallCountBuilder {
        <ScannerTokensSubscriptionParamsCallCountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerTokensSubscriptionParamsCallCountBuilder {
    max: Option<i64>,
    min: Option<i64>,
}

impl ScannerTokensSubscriptionParamsCallCountBuilder {
    pub fn max(mut self, value: i64) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: i64) -> Self {
        self.min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerTokensSubscriptionParamsCallCount`].
    pub fn build(self) -> Result<ScannerTokensSubscriptionParamsCallCount, BuildError> {
        Ok(ScannerTokensSubscriptionParamsCallCount {
            max: self.max,
            min: self.min,
        })
    }
}
