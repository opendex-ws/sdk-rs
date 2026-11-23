pub use crate::prelude::*;

/// Details returned after updating a sell target. `request` contains the target ID and submitted replacement configuration, `target` contains the resulting live target, and `appliedSettings`, when present, contains the effective trade settings.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateTargetDetail {
    /// Always omitted. Updating a target does not change trade settings.
    #[serde(rename = "appliedSettings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_settings: Option<UpdateTargetDetailAppliedSettings>,
    /// Echo of the submitted target update.
    pub request: UpdateTargetRequest,
    /// The live target after the update, with `status` set to `LIVE`.
    pub target: TradeTarget,
}

impl UpdateTargetDetail {
    pub fn builder() -> UpdateTargetDetailBuilder {
        <UpdateTargetDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateTargetDetailBuilder {
    applied_settings: Option<UpdateTargetDetailAppliedSettings>,
    request: Option<UpdateTargetRequest>,
    target: Option<TradeTarget>,
}

impl UpdateTargetDetailBuilder {
    pub fn applied_settings(mut self, value: UpdateTargetDetailAppliedSettings) -> Self {
        self.applied_settings = Some(value);
        self
    }

    pub fn request(mut self, value: UpdateTargetRequest) -> Self {
        self.request = Some(value);
        self
    }

    pub fn target(mut self, value: TradeTarget) -> Self {
        self.target = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateTargetDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`request`](UpdateTargetDetailBuilder::request)
    /// - [`target`](UpdateTargetDetailBuilder::target)
    pub fn build(self) -> Result<UpdateTargetDetail, BuildError> {
        Ok(UpdateTargetDetail {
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
