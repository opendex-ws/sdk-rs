pub use crate::prelude::*;

/// WebSocket command that starts an authenticated subscription to the `bots:trades:active` topic, optionally filtered and paginated with `params`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeBotsTradesActiveCommand {
    /// Optional filters and cursor boundaries for the active bot-trades stream. Filters are `sourceType` (`CALLER`, `TG`, `LIST`, or `WALLET`) and `chain` (`SOL`). `startCursor` alone is rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<BotsLivecursorParams>,
    /// Optional client-supplied identifier. The server echoes it in the `subscribed` acknowledgment and in errors generated while processing this command.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeBotsTradesActiveCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeBotsTradesActiveCommandType,
}

impl WsSubscribeBotsTradesActiveCommand {
    pub fn builder() -> WsSubscribeBotsTradesActiveCommandBuilder {
        <WsSubscribeBotsTradesActiveCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeBotsTradesActiveCommandBuilder {
    params: Option<BotsLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeBotsTradesActiveCommandTopic>,
    r#type: Option<WsSubscribeBotsTradesActiveCommandType>,
}

impl WsSubscribeBotsTradesActiveCommandBuilder {
    pub fn params(mut self, value: BotsLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeBotsTradesActiveCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeBotsTradesActiveCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeBotsTradesActiveCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeBotsTradesActiveCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeBotsTradesActiveCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeBotsTradesActiveCommand, BuildError> {
        Ok(WsSubscribeBotsTradesActiveCommand {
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
