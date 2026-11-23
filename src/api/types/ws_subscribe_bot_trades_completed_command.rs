pub use crate::prelude::*;

/// WebSocket command that subscribes an authenticated client to completed-trade updates for one bot.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeBotTradesCompletedCommand {
    /// Optional cursor window for the subscription. Provide both `startCursor` and `endCursor` for a fixed completed-trades range. The completed bot-trades topic requires authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<LivecursorWindowParams>,
    /// Optional client-supplied correlation identifier. When provided, the server echoes it in the `subscribed` acknowledgement or in an error response for this subscription request.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Authenticated topic for a bot’s completed trades. Use `bots:{botId}:trades:completed`, replacing `botId` with the bot’s UUID.
    pub topic: String,
    /// Message type.
    pub r#type: WsSubscribeBotTradesCompletedCommandType,
}

impl WsSubscribeBotTradesCompletedCommand {
    pub fn builder() -> WsSubscribeBotTradesCompletedCommandBuilder {
        <WsSubscribeBotTradesCompletedCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeBotTradesCompletedCommandBuilder {
    params: Option<LivecursorWindowParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeBotTradesCompletedCommandType>,
}

impl WsSubscribeBotTradesCompletedCommandBuilder {
    pub fn params(mut self, value: LivecursorWindowParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeBotTradesCompletedCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeBotTradesCompletedCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeBotTradesCompletedCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeBotTradesCompletedCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeBotTradesCompletedCommand, BuildError> {
        Ok(WsSubscribeBotTradesCompletedCommand {
            params: self.params,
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
