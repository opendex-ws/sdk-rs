pub use crate::prelude::*;

/// WebSocket command that subscribes to all supported live event streams for a token. Send `type: "subscribe"` with a `token:{chain}:{address}` topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTokenAllCommand {
    /// Optional client-supplied identifier echoed in the `subscribed` acknowledgement or subscription error. If omitted, no identifier is returned.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Catch-all token topic in the form `token:{chain}:{address}`. `{chain}` must be `SOL` or `RH`; `{address}` is the token identifier.
    pub topic: String,
    /// Must be `subscribe`.
    pub r#type: WsSubscribeTokenAllCommandType,
}

impl WsSubscribeTokenAllCommand {
    pub fn builder() -> WsSubscribeTokenAllCommandBuilder {
        <WsSubscribeTokenAllCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTokenAllCommandBuilder {
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTokenAllCommandType>,
}

impl WsSubscribeTokenAllCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTokenAllCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTokenAllCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTokenAllCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTokenAllCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTokenAllCommand, BuildError> {
        Ok(WsSubscribeTokenAllCommand {
            request_id: self.request_id,
            topic: self
                .topic
                .ok_or_else(|| BuildError::missing_field("topic"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
