pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CustomSignalWebhookResponse {
    /// Server acceptance time in ISO 8601 format, associated with the resolved price snapshot.
    #[serde(rename = "acceptedAt")]
    pub accepted_at: String,
    /// Stable ID of the stored call. A repeated producer request creates a separate call.
    #[serde(rename = "callId")]
    pub call_id: String,
    /// Opaque caller ID assigned by the server within this integration.
    #[serde(rename = "callerId")]
    pub caller_id: String,
    /// Optional nonfatal avatar update warnings. The call and delivery event are already stored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<CustomSignalWebhookWarning>>,
}

impl CustomSignalWebhookResponse {
    pub fn builder() -> CustomSignalWebhookResponseBuilder {
        <CustomSignalWebhookResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalWebhookResponseBuilder {
    accepted_at: Option<String>,
    call_id: Option<String>,
    caller_id: Option<String>,
    warnings: Option<Vec<CustomSignalWebhookWarning>>,
}

impl CustomSignalWebhookResponseBuilder {
    pub fn accepted_at(mut self, value: impl Into<String>) -> Self {
        self.accepted_at = Some(value.into());
        self
    }

    pub fn call_id(mut self, value: impl Into<String>) -> Self {
        self.call_id = Some(value.into());
        self
    }

    pub fn caller_id(mut self, value: impl Into<String>) -> Self {
        self.caller_id = Some(value.into());
        self
    }

    pub fn warnings(mut self, value: Vec<CustomSignalWebhookWarning>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalWebhookResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`accepted_at`](CustomSignalWebhookResponseBuilder::accepted_at)
    /// - [`call_id`](CustomSignalWebhookResponseBuilder::call_id)
    /// - [`caller_id`](CustomSignalWebhookResponseBuilder::caller_id)
    pub fn build(self) -> Result<CustomSignalWebhookResponse, BuildError> {
        Ok(CustomSignalWebhookResponse {
            accepted_at: self
                .accepted_at
                .ok_or_else(|| BuildError::missing_field("accepted_at"))?,
            call_id: self
                .call_id
                .ok_or_else(|| BuildError::missing_field("call_id"))?,
            caller_id: self
                .caller_id
                .ok_or_else(|| BuildError::missing_field("caller_id"))?,
            warnings: self.warnings,
        })
    }
}
