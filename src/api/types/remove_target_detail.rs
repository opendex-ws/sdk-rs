pub use crate::prelude::*;

/// Details returned after removing a sell target. The `request` echoes the UUID used to identify the target; `appliedSettings` is omitted for this operation.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RemoveTargetDetail {
    /// Always omitted. Removing a target does not change trade settings.
    #[serde(rename = "appliedSettings")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applied_settings: Option<RemoveTargetDetailAppliedSettings>,
    /// The request that identified the target to remove, including the target’s UUID.
    pub request: RemoveTargetRequest,
}

impl RemoveTargetDetail {
    pub fn builder() -> RemoveTargetDetailBuilder {
        <RemoveTargetDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RemoveTargetDetailBuilder {
    applied_settings: Option<RemoveTargetDetailAppliedSettings>,
    request: Option<RemoveTargetRequest>,
}

impl RemoveTargetDetailBuilder {
    pub fn applied_settings(mut self, value: RemoveTargetDetailAppliedSettings) -> Self {
        self.applied_settings = Some(value);
        self
    }

    pub fn request(mut self, value: RemoveTargetRequest) -> Self {
        self.request = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RemoveTargetDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`request`](RemoveTargetDetailBuilder::request)
    pub fn build(self) -> Result<RemoveTargetDetail, BuildError> {
        Ok(RemoveTargetDetail {
            applied_settings: self.applied_settings,
            request: self
                .request
                .ok_or_else(|| BuildError::missing_field("request"))?,
        })
    }
}
