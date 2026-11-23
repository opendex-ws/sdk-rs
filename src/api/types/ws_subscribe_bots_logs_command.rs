pub use crate::prelude::*;

/// WebSocket command that subscribes an authenticated client to bot-log updates on the `bots:logs` topic. Send `type: "subscribe"` and `topic: "bots:logs"`; omit `params` for the default live window or provide log filters and cursor options.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeBotsLogsCommand {
    /// Optional parameters for filtering the authenticated `bots:logs` subscription and selecting its cursor window. Send an object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<BotsLogsLivecursorParams>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. No format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeBotsLogsCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeBotsLogsCommandType,
}

impl WsSubscribeBotsLogsCommand {
    pub fn builder() -> WsSubscribeBotsLogsCommandBuilder {
        <WsSubscribeBotsLogsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeBotsLogsCommandBuilder {
    params: Option<BotsLogsLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeBotsLogsCommandTopic>,
    r#type: Option<WsSubscribeBotsLogsCommandType>,
}

impl WsSubscribeBotsLogsCommandBuilder {
    pub fn params(mut self, value: BotsLogsLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeBotsLogsCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeBotsLogsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeBotsLogsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeBotsLogsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeBotsLogsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeBotsLogsCommand, BuildError> {
        Ok(WsSubscribeBotsLogsCommand {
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
