pub use crate::prelude::*;

/// WebSocket command for subscribing to live token-safety updates for the token identified by the topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTokenSafetyCommand {
    /// Optional client-supplied correlation identifier for the subscription request. If provided, it is echoed unchanged in the successful `subscribed` acknowledgement; if omitted, the acknowledgement omits this field.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Token-safety subscription topic in the form `token:{chain}:{address}:safety`. `{chain}` must be `SOL` or `RH`; `{address}` identifies the token or pair and must not contain a colon.
    pub topic: String,
    /// Subscription command operation.
    pub r#type: WsSubscribeTokenSafetyCommandType,
}

impl WsSubscribeTokenSafetyCommand {
    pub fn builder() -> WsSubscribeTokenSafetyCommandBuilder {
        <WsSubscribeTokenSafetyCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTokenSafetyCommandBuilder {
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTokenSafetyCommandType>,
}

impl WsSubscribeTokenSafetyCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTokenSafetyCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTokenSafetyCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTokenSafetyCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTokenSafetyCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTokenSafetyCommand, BuildError> {
        Ok(WsSubscribeTokenSafetyCommand {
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
