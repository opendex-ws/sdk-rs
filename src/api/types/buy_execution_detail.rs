pub use crate::prelude::*;

/// Details of the buy request used for an execution and the settings applied to it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BuyExecutionDetail {
    /// Settings used for this buy. Omitted only when an inline buy supplied none and the defaults applied.
    #[serde(rename = "appliedSettings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_settings: Option<BuyExecutionDetailAppliedSettings>,
    /// The buy intent submitted for this execution, including the purchase amount, strategy, and optional pair address.
    pub request: BuyIntent,
}

impl BuyExecutionDetail {
    pub fn builder() -> BuyExecutionDetailBuilder {
        <BuyExecutionDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BuyExecutionDetailBuilder {
    applied_settings: Option<BuyExecutionDetailAppliedSettings>,
    request: Option<BuyIntent>,
}

impl BuyExecutionDetailBuilder {
    pub fn applied_settings(mut self, value: BuyExecutionDetailAppliedSettings) -> Self {
        self.applied_settings = Some(value);
        self
    }

    pub fn request(mut self, value: BuyIntent) -> Self {
        self.request = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BuyExecutionDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`request`](BuyExecutionDetailBuilder::request)
    pub fn build(self) -> Result<BuyExecutionDetail, BuildError> {
        Ok(BuyExecutionDetail {
            applied_settings: self.applied_settings,
            request: self
                .request
                .ok_or_else(|| BuildError::missing_field("request"))?,
        })
    }
}
