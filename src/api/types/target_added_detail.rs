pub use crate::prelude::*;

/// Details of an accepted `ADD_TARGET` action, including the submitted target configuration, the live target created by the server, and any trade-setting changes applied by the action.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TargetAddedDetail {
    /// Identifies the operation that produced this result.
    pub action: TargetAddedDetailAction,
    /// Always an empty object. Adding a target does not change trade settings.
    #[serde(rename = "appliedSettings")]
    pub applied_settings: TargetAddedDetailAppliedSettings,
    /// The add-target request associated with this result.
    pub request: AddTargetRequest,
    /// The new target, with its server-assigned ID and `status` set to `LIVE`. A stop-loss that omits `mode` becomes `NORMAL`.
    pub target: TradeTarget,
}

impl TargetAddedDetail {
    pub fn builder() -> TargetAddedDetailBuilder {
        <TargetAddedDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TargetAddedDetailBuilder {
    action: Option<TargetAddedDetailAction>,
    applied_settings: Option<TargetAddedDetailAppliedSettings>,
    request: Option<AddTargetRequest>,
    target: Option<TradeTarget>,
}

impl TargetAddedDetailBuilder {
    pub fn action(mut self, value: TargetAddedDetailAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn applied_settings(mut self, value: TargetAddedDetailAppliedSettings) -> Self {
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

    /// Consumes the builder and constructs a [`TargetAddedDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](TargetAddedDetailBuilder::action)
    /// - [`applied_settings`](TargetAddedDetailBuilder::applied_settings)
    /// - [`request`](TargetAddedDetailBuilder::request)
    /// - [`target`](TargetAddedDetailBuilder::target)
    pub fn build(self) -> Result<TargetAddedDetail, BuildError> {
        Ok(TargetAddedDetail {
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
