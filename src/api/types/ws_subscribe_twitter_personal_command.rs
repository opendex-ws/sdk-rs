pub use crate::prelude::*;

/// WebSocket command for subscribing an authenticated connection to the user's personal X/Twitter event feed on `twitter:personal`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTwitterPersonalCommand {
    /// Optional filters for the personal X/Twitter feed. Send a `TwitterFeedFilterParams` object, or omit `params` or set it to `null` to subscribe without filters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<TwitterFeedFilterParams>,
    /// Optional client-defined correlation identifier. The server echoes it in the subscription acknowledgement or related error response when supplied as `requestId` or `request_id`; no format or uniqueness constraint is enforced.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeTwitterPersonalCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeTwitterPersonalCommandType,
}

impl WsSubscribeTwitterPersonalCommand {
    pub fn builder() -> WsSubscribeTwitterPersonalCommandBuilder {
        <WsSubscribeTwitterPersonalCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTwitterPersonalCommandBuilder {
    params: Option<TwitterFeedFilterParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeTwitterPersonalCommandTopic>,
    r#type: Option<WsSubscribeTwitterPersonalCommandType>,
}

impl WsSubscribeTwitterPersonalCommandBuilder {
    pub fn params(mut self, value: TwitterFeedFilterParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeTwitterPersonalCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTwitterPersonalCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTwitterPersonalCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTwitterPersonalCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTwitterPersonalCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTwitterPersonalCommand, BuildError> {
        Ok(WsSubscribeTwitterPersonalCommand {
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
