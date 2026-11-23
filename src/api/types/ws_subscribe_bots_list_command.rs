pub use crate::prelude::*;

/// Command to subscribe to the authenticated `bots:list` stream.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeBotsListCommand {
    /// Filters and cursor boundaries for the `bots:list` subscription. Supported members are `limit`, `sourceType`, `chain`, `endCursor`, and `startCursor`. `sourceType` accepts `CALLER`, `TG`, `LIST`, or `WALLET`. `chain` accepts `SOL`. An `endCursor` alone selects a live window, while both cursors select a fixed window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<BotsLivecursorParams>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. The legacy `request_id` spelling is also accepted; no format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeBotsListCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeBotsListCommandType,
}

impl WsSubscribeBotsListCommand {
    pub fn builder() -> WsSubscribeBotsListCommandBuilder {
        <WsSubscribeBotsListCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeBotsListCommandBuilder {
    params: Option<BotsLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeBotsListCommandTopic>,
    r#type: Option<WsSubscribeBotsListCommandType>,
}

impl WsSubscribeBotsListCommandBuilder {
    pub fn params(mut self, value: BotsLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeBotsListCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeBotsListCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeBotsListCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeBotsListCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeBotsListCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeBotsListCommand, BuildError> {
        Ok(WsSubscribeBotsListCommand {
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
