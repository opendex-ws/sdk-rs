pub use crate::prelude::*;

/// WebSocket command that subscribes the connection to live updates for the memepool page. Set `type` to `subscribe` and `topic` to `page:memepool`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribePageMemepoolCommand {
    /// Optional `MemepoolPageRequest` parameters for configuring the memepool page subscription. Omit it or set it to `null` to use the default request and source settings for all memepool sections.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<MemepoolPageRequest>,
    /// Optional client-supplied correlation identifier. When provided, the server echoes it in the `subscribed` response or an error response for this subscription request. Client messages may provide it as `requestId` or `request_id`.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribePageMemepoolCommandTopic,
    /// Command type.
    pub r#type: WsSubscribePageMemepoolCommandType,
}

impl WsSubscribePageMemepoolCommand {
    pub fn builder() -> WsSubscribePageMemepoolCommandBuilder {
        <WsSubscribePageMemepoolCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribePageMemepoolCommandBuilder {
    params: Option<MemepoolPageRequest>,
    request_id: Option<String>,
    topic: Option<WsSubscribePageMemepoolCommandTopic>,
    r#type: Option<WsSubscribePageMemepoolCommandType>,
}

impl WsSubscribePageMemepoolCommandBuilder {
    pub fn params(mut self, value: MemepoolPageRequest) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribePageMemepoolCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribePageMemepoolCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribePageMemepoolCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribePageMemepoolCommandBuilder::topic)
    /// - [`r#type`](WsSubscribePageMemepoolCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribePageMemepoolCommand, BuildError> {
        Ok(WsSubscribePageMemepoolCommand {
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
