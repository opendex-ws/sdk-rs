pub use crate::prelude::*;

/// Command that subscribes the authenticated connection to live active-trade updates for one bot.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeBotTradesActiveCommand {
    /// Optional cursor bounds for the bot’s active-trades subscription. Provide `endCursor` to select the tail, or provide both `startCursor` and `endCursor` to select a fixed window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<LivecursorWindowParams>,
    /// Optional client-provided identifier echoed in the `subscribed` acknowledgement or in an error for this subscribe request. Use it to correlate the server’s response with the request; it does not identify the subscription.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Bot-specific active-trade subscription topic in the format `bots:{botId}:trades:active`, where `botId` is the bot's UUID. For example: `bots:550e8400-e29b-41d4-a716-446655440000:trades:active`.
    pub topic: String,
    /// Subscription command type. Set this field to `subscribe`.
    pub r#type: WsSubscribeBotTradesActiveCommandType,
}

impl WsSubscribeBotTradesActiveCommand {
    pub fn builder() -> WsSubscribeBotTradesActiveCommandBuilder {
        <WsSubscribeBotTradesActiveCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeBotTradesActiveCommandBuilder {
    params: Option<LivecursorWindowParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeBotTradesActiveCommandType>,
}

impl WsSubscribeBotTradesActiveCommandBuilder {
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

    pub fn r#type(mut self, value: WsSubscribeBotTradesActiveCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeBotTradesActiveCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeBotTradesActiveCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeBotTradesActiveCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeBotTradesActiveCommand, BuildError> {
        Ok(WsSubscribeBotTradesActiveCommand {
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
