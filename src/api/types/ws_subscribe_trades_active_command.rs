pub use crate::prelude::*;

/// WebSocket command that subscribes the authenticated user to live updates for their active trades. Set `type` to `"subscribe"` and `topic` to `"trades:active"`; optionally provide a cursor window in `params`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTradesActiveCommand {
    /// Optional cursor window for the subscription. Provide `endCursor` to include trades from the current head through that cursor while remaining live. Provide both `startCursor` and `endCursor` for a fixed range that excludes later head trades. Omit it or set it to `null` to receive new trades from the current head.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<LivecursorWindowParams>,
    /// Optional client-supplied string used to correlate this subscribe request with its `subscribed` acknowledgement or an `error` response. If omitted, the server omits `requestId` from those responses.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeTradesActiveCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeTradesActiveCommandType,
}

impl WsSubscribeTradesActiveCommand {
    pub fn builder() -> WsSubscribeTradesActiveCommandBuilder {
        <WsSubscribeTradesActiveCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTradesActiveCommandBuilder {
    params: Option<LivecursorWindowParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeTradesActiveCommandTopic>,
    r#type: Option<WsSubscribeTradesActiveCommandType>,
}

impl WsSubscribeTradesActiveCommandBuilder {
    pub fn params(mut self, value: LivecursorWindowParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeTradesActiveCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTradesActiveCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTradesActiveCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTradesActiveCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTradesActiveCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTradesActiveCommand, BuildError> {
        Ok(WsSubscribeTradesActiveCommand {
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
