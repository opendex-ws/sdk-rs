pub use crate::prelude::*;

/// Authenticated WebSocket command that subscribes to the authenticated user’s completed trades. Set `type` to `"subscribe"` and `topic` to `"trades:completed"`; optionally provide cursor bounds in `params`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTradesCompletedCommand {
    /// Optional cursor window for the completed-trades subscription. Provide opaque `startCursor` and/or `endCursor` strings; omit it or set it to `null` for a live window. `startCursor` requires `endCursor`. Invalid cursors or unknown fields cause a subscription error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<LivecursorWindowParams>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. The legacy `request_id` spelling is also accepted; no format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeTradesCompletedCommandTopic,
    /// Command type.
    pub r#type: WsSubscribeTradesCompletedCommandType,
}

impl WsSubscribeTradesCompletedCommand {
    pub fn builder() -> WsSubscribeTradesCompletedCommandBuilder {
        <WsSubscribeTradesCompletedCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTradesCompletedCommandBuilder {
    params: Option<LivecursorWindowParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeTradesCompletedCommandTopic>,
    r#type: Option<WsSubscribeTradesCompletedCommandType>,
}

impl WsSubscribeTradesCompletedCommandBuilder {
    pub fn params(mut self, value: LivecursorWindowParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeTradesCompletedCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTradesCompletedCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTradesCompletedCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTradesCompletedCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTradesCompletedCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTradesCompletedCommand, BuildError> {
        Ok(WsSubscribeTradesCompletedCommand {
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
