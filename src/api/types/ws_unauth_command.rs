pub use crate::prelude::*;

/// WebSocket command that clears the connection’s authentication state.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsUnauthCommand {
    /// Optional client-supplied correlation identifier. When provided, the server echoes it in the `unauth_success` or error response; when omitted, the response omits `requestId`.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Set this value to `unauth` to clear authentication for the WebSocket connection. Authentication-required subscriptions are removed, and the server returns `unauth_success` on success or an error response if clearing authentication fails.
    pub r#type: WsUnauthCommandType,
}

impl WsUnauthCommand {
    pub fn builder() -> WsUnauthCommandBuilder {
        <WsUnauthCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUnauthCommandBuilder {
    request_id: Option<String>,
    r#type: Option<WsUnauthCommandType>,
}

impl WsUnauthCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsUnauthCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsUnauthCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](WsUnauthCommandBuilder::r#type)
    pub fn build(self) -> Result<WsUnauthCommand, BuildError> {
        Ok(WsUnauthCommand {
            request_id: self.request_id,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
