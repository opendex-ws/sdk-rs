pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerTrenchesSubscriptionParamsTweetCount {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
}

impl ScannerTrenchesSubscriptionParamsTweetCount {
    pub fn builder() -> ScannerTrenchesSubscriptionParamsTweetCountBuilder {
        <ScannerTrenchesSubscriptionParamsTweetCountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerTrenchesSubscriptionParamsTweetCountBuilder {
    max: Option<i64>,
    min: Option<i64>,
}

impl ScannerTrenchesSubscriptionParamsTweetCountBuilder {
    pub fn max(mut self, value: i64) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: i64) -> Self {
        self.min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerTrenchesSubscriptionParamsTweetCount`].
    pub fn build(self) -> Result<ScannerTrenchesSubscriptionParamsTweetCount, BuildError> {
        Ok(ScannerTrenchesSubscriptionParamsTweetCount {
            max: self.max,
            min: self.min,
        })
    }
}
