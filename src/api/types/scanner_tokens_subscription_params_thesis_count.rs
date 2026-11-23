pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerTokensSubscriptionParamsThesisCount {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
}

impl ScannerTokensSubscriptionParamsThesisCount {
    pub fn builder() -> ScannerTokensSubscriptionParamsThesisCountBuilder {
        <ScannerTokensSubscriptionParamsThesisCountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerTokensSubscriptionParamsThesisCountBuilder {
    max: Option<i64>,
    min: Option<i64>,
}

impl ScannerTokensSubscriptionParamsThesisCountBuilder {
    pub fn max(mut self, value: i64) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: i64) -> Self {
        self.min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerTokensSubscriptionParamsThesisCount`].
    pub fn build(self) -> Result<ScannerTokensSubscriptionParamsThesisCount, BuildError> {
        Ok(ScannerTokensSubscriptionParamsThesisCount {
            max: self.max,
            min: self.min,
        })
    }
}
