pub use crate::prelude::*;

/// WebSocket command for subscribing an authenticated client to completed bot trades on the `bots:trades:completed` topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeBotsTradesCompletedCommand {
    /// Pagination and filters for completed bot trades. Omit it or set it to `null` for a live window limited to 20 items, or send an object with `limit`, `sourceType`, `chain`, `startCursor`, and/or `endCursor`. `endCursor` alone resumes a live window, while both cursors select a fixed window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<BotsLivecursorParams>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. No format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic. Set this value to `bots:trades:completed`.
    pub topic: WsSubscribeBotsTradesCompletedCommandTopic,
    /// WebSocket command type. Set this value to `subscribe`.
    pub r#type: WsSubscribeBotsTradesCompletedCommandType,
}

impl WsSubscribeBotsTradesCompletedCommand {
    pub fn builder() -> WsSubscribeBotsTradesCompletedCommandBuilder {
        <WsSubscribeBotsTradesCompletedCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeBotsTradesCompletedCommandBuilder {
    params: Option<BotsLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeBotsTradesCompletedCommandTopic>,
    r#type: Option<WsSubscribeBotsTradesCompletedCommandType>,
}

impl WsSubscribeBotsTradesCompletedCommandBuilder {
    pub fn params(mut self, value: BotsLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeBotsTradesCompletedCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeBotsTradesCompletedCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeBotsTradesCompletedCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeBotsTradesCompletedCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeBotsTradesCompletedCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeBotsTradesCompletedCommand, BuildError> {
        Ok(WsSubscribeBotsTradesCompletedCommand {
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
