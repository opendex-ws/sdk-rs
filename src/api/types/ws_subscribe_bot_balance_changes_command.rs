pub use crate::prelude::*;

/// Authenticated WebSocket command that subscribes to balance-change events for the bot UUID specified in `bots:{botId}:balance-changes`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeBotBalanceChangesCommand {
    /// Optional parameters for the initial balance-change window. Providing `startCursor` creates a fixed window; otherwise, the window remains live.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<BotBalanceChangesLivecursorParams>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. The legacy `request_id` spelling is also accepted; no format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Bot-specific balance-change subscription topic in the form `bots:{botId}:balance-changes`, where `{botId}` is the bot's UUID. For example: `bots:550e8400-e29b-41d4-a716-446655440000:balance-changes`.
    pub topic: String,
    /// Subscription command type.
    pub r#type: WsSubscribeBotBalanceChangesCommandType,
}

impl WsSubscribeBotBalanceChangesCommand {
    pub fn builder() -> WsSubscribeBotBalanceChangesCommandBuilder {
        <WsSubscribeBotBalanceChangesCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeBotBalanceChangesCommandBuilder {
    params: Option<BotBalanceChangesLivecursorParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeBotBalanceChangesCommandType>,
}

impl WsSubscribeBotBalanceChangesCommandBuilder {
    pub fn params(mut self, value: BotBalanceChangesLivecursorParams) -> Self {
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

    pub fn r#type(mut self, value: WsSubscribeBotBalanceChangesCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeBotBalanceChangesCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeBotBalanceChangesCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeBotBalanceChangesCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeBotBalanceChangesCommand, BuildError> {
        Ok(WsSubscribeBotBalanceChangesCommand {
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
