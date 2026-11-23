pub use crate::prelude::*;

/// Details returned after processing an add-target request, including the request, the resulting trade target, and any trade settings applied.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AddTargetDetail {
    /// Always omitted. Adding a target does not change trade settings.
    #[serde(rename = "appliedSettings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_settings: Option<AddTargetDetailAppliedSettings>,
    /// The add-target request processed to produce this response.
    pub request: AddTargetRequest,
    /// The new target, with its server-assigned ID and `status` set to `LIVE`. A stop-loss that omits `mode` becomes `NORMAL`.
    pub target: TradeTarget,
}

impl AddTargetDetail {
    pub fn builder() -> AddTargetDetailBuilder {
        <AddTargetDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddTargetDetailBuilder {
    applied_settings: Option<AddTargetDetailAppliedSettings>,
    request: Option<AddTargetRequest>,
    target: Option<TradeTarget>,
}

impl AddTargetDetailBuilder {
    pub fn applied_settings(mut self, value: AddTargetDetailAppliedSettings) -> Self {
        self.applied_settings = Some(value);
        self
    }

    pub fn request(mut self, value: AddTargetRequest) -> Self {
        self.request = Some(value);
        self
    }

    pub fn target(mut self, value: TradeTarget) -> Self {
        self.target = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AddTargetDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`request`](AddTargetDetailBuilder::request)
    /// - [`target`](AddTargetDetailBuilder::target)
    pub fn build(self) -> Result<AddTargetDetail, BuildError> {
        Ok(AddTargetDetail {
            applied_settings: self.applied_settings,
            request: self
                .request
                .ok_or_else(|| BuildError::missing_field("request"))?,
            target: self
                .target
                .ok_or_else(|| BuildError::missing_field("target"))?,
        })
    }
}
