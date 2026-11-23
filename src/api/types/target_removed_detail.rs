pub use crate::prelude::*;

/// Details returned after a target is removed, including the removal request and the settings applied at that time. The response does not include the removed target object.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TargetRemovedDetail {
    /// Identifies the completed action.
    pub action: TargetRemovedDetailAction,
    /// Always an empty object. Removing a target does not change trade settings.
    #[serde(rename = "appliedSettings")]
    pub applied_settings: TargetRemovedDetailAppliedSettings,
    /// Echo of the remove-target request, holding the removed target's ID.
    pub request: RemoveTargetRequest,
}

impl TargetRemovedDetail {
    pub fn builder() -> TargetRemovedDetailBuilder {
        <TargetRemovedDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TargetRemovedDetailBuilder {
    action: Option<TargetRemovedDetailAction>,
    applied_settings: Option<TargetRemovedDetailAppliedSettings>,
    request: Option<RemoveTargetRequest>,
}

impl TargetRemovedDetailBuilder {
    pub fn action(mut self, value: TargetRemovedDetailAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn applied_settings(mut self, value: TargetRemovedDetailAppliedSettings) -> Self {
        self.applied_settings = Some(value);
        self
    }

    pub fn request(mut self, value: RemoveTargetRequest) -> Self {
        self.request = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TargetRemovedDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](TargetRemovedDetailBuilder::action)
    /// - [`applied_settings`](TargetRemovedDetailBuilder::applied_settings)
    /// - [`request`](TargetRemovedDetailBuilder::request)
    pub fn build(self) -> Result<TargetRemovedDetail, BuildError> {
        Ok(TargetRemovedDetail {
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            applied_settings: self
                .applied_settings
                .ok_or_else(|| BuildError::missing_field("applied_settings"))?,
            request: self
                .request
                .ok_or_else(|| BuildError::missing_field("request"))?,
        })
    }
}
