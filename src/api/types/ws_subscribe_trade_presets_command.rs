pub use crate::prelude::*;

/// Authenticated WebSocket command that subscribes to the current user's trade-preset state. Set `type` to `subscribe` and `topic` to `trade:presets`; `requestId` is optional and is echoed in the acknowledgement.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTradePresetsCommand {
    /// Optional client-supplied correlation identifier. When provided, the server echoes it in the subscription acknowledgment or error response; when omitted, those responses do not include it, and subscription behavior is unchanged.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Set this value exactly to `trade:presets`. This authenticated topic delivers the authenticated user's trade preset updates.
    pub topic: WsSubscribeTradePresetsCommandTopic,
    /// Set this WebSocket command type exactly to `subscribe`.
    pub r#type: WsSubscribeTradePresetsCommandType,
}

impl WsSubscribeTradePresetsCommand {
    pub fn builder() -> WsSubscribeTradePresetsCommandBuilder {
        <WsSubscribeTradePresetsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTradePresetsCommandBuilder {
    request_id: Option<String>,
    topic: Option<WsSubscribeTradePresetsCommandTopic>,
    r#type: Option<WsSubscribeTradePresetsCommandType>,
}

impl WsSubscribeTradePresetsCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeTradePresetsCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTradePresetsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTradePresetsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTradePresetsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTradePresetsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTradePresetsCommand, BuildError> {
        Ok(WsSubscribeTradePresetsCommand {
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
