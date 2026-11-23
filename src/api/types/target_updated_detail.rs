pub use crate::prelude::*;

/// WebSocket detail for a successful `UPDATE_TARGET` action, containing the echoed request, resulting live target, and partial trade-settings diff.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TargetUpdatedDetail {
    /// Identifies the action that produced this detail; always `UPDATE_TARGET`.
    pub action: TargetUpdatedDetailAction,
    /// Always an empty object. Updating a target does not change trade settings.
    #[serde(rename = "appliedSettings")]
    pub applied_settings: TargetUpdatedDetailAppliedSettings,
    /// Echo of the accepted target update. A stop-loss that omits `mode` is echoed as `NORMAL`.
    pub request: UpdateTargetRequest,
    /// The live target after the replacement.
    pub target: TradeTarget,
}

impl TargetUpdatedDetail {
    pub fn builder() -> TargetUpdatedDetailBuilder {
        <TargetUpdatedDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TargetUpdatedDetailBuilder {
    action: Option<TargetUpdatedDetailAction>,
    applied_settings: Option<TargetUpdatedDetailAppliedSettings>,
    request: Option<UpdateTargetRequest>,
    target: Option<TradeTarget>,
}

impl TargetUpdatedDetailBuilder {
    pub fn action(mut self, value: TargetUpdatedDetailAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn applied_settings(mut self, value: TargetUpdatedDetailAppliedSettings) -> Self {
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

    /// Consumes the builder and constructs a [`TargetUpdatedDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](TargetUpdatedDetailBuilder::action)
    /// - [`applied_settings`](TargetUpdatedDetailBuilder::applied_settings)
    /// - [`request`](TargetUpdatedDetailBuilder::request)
    /// - [`target`](TargetUpdatedDetailBuilder::target)
    pub fn build(self) -> Result<TargetUpdatedDetail, BuildError> {
        Ok(TargetUpdatedDetail {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            applied_settings: self
                .applied_settings
                .ok_or_else(|| BuildError::missing_field("applied_settings"))?,
            request: self
                .request
                .ok_or_else(|| BuildError::missing_field("request"))?,
            target: self
                .target
                .ok_or_else(|| BuildError::missing_field("target"))?,
        })
    }
}
