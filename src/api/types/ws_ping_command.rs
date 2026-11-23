pub use crate::prelude::*;

/// Client-to-server keep-alive message. The server replies with a `pong` after all data queued before this ping has been written.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsPingCommand {
    /// Optional client-supplied identifier echoed in the server's `pong` response to correlate it with this ping. If omitted or `null`, the `pong` omits `requestId`.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Message discriminator.
    pub r#type: WsPingCommandType,
}

impl WsPingCommand {
    pub fn builder() -> WsPingCommandBuilder {
        <WsPingCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsPingCommandBuilder {
    request_id: Option<String>,
    r#type: Option<WsPingCommandType>,
}

impl WsPingCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsPingCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsPingCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](WsPingCommandBuilder::r#type)
    pub fn build(self) -> Result<WsPingCommand, BuildError> {
        Ok(WsPingCommand {
            request_id: self.request_id,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
