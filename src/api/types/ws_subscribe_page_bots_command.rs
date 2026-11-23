pub use crate::prelude::*;

/// Authenticated WebSocket command that subscribes the connection to the aggregate `page:bots` topic. You may provide optional `BotsPageRequest` parameters for the bot-page data and subsequent updates.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribePageBotsCommand {
    /// Optional parameters for the `page:bots` subscription. Omit it or set it to `null` to use the page's default source set. Send a `BotsPageRequest` object to provide source-specific filters or cursors; unknown or invalid fields reject the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<BotsPageRequest>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. The legacy `request_id` spelling is also accepted; no format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribePageBotsCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribePageBotsCommandType,
}

impl WsSubscribePageBotsCommand {
    pub fn builder() -> WsSubscribePageBotsCommandBuilder {
        <WsSubscribePageBotsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribePageBotsCommandBuilder {
    params: Option<BotsPageRequest>,
    request_id: Option<String>,
    topic: Option<WsSubscribePageBotsCommandTopic>,
    r#type: Option<WsSubscribePageBotsCommandType>,
}

impl WsSubscribePageBotsCommandBuilder {
    pub fn params(mut self, value: BotsPageRequest) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribePageBotsCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribePageBotsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribePageBotsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribePageBotsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribePageBotsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribePageBotsCommand, BuildError> {
        Ok(WsSubscribePageBotsCommand {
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
