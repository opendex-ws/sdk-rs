pub use crate::prelude::*;

/// Authenticated WebSocket command that subscribes to log updates for a specific bot topic, optionally with an initial cursor window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeBotLogsCommand {
    /// Optional initial cursor window for the bot log stream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<BotLogsLivecursorParams>,
    /// Optional client-supplied correlation value. When provided, it is echoed unchanged in the `subscribed` acknowledgement or subscribe error; when omitted, the response omits it. The legacy `request_id` spelling is also accepted.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Authenticated bot-log topic in the form `bots:{botId}:logs`, where `{botId}` is a hexadecimal UUID.
    pub topic: String,
    /// Subscription command type. Set this field to `subscribe`.
    pub r#type: WsSubscribeBotLogsCommandType,
}

impl WsSubscribeBotLogsCommand {
    pub fn builder() -> WsSubscribeBotLogsCommandBuilder {
        <WsSubscribeBotLogsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeBotLogsCommandBuilder {
    params: Option<BotLogsLivecursorParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeBotLogsCommandType>,
}

impl WsSubscribeBotLogsCommandBuilder {
    pub fn params(mut self, value: BotLogsLivecursorParams) -> Self {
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

    pub fn r#type(mut self, value: WsSubscribeBotLogsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeBotLogsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeBotLogsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeBotLogsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeBotLogsCommand, BuildError> {
        Ok(WsSubscribeBotLogsCommand {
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
