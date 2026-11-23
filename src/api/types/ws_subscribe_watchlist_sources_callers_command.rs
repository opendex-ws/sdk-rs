pub use crate::prelude::*;

/// WebSocket command to subscribe to the public caller-source catalog and receive `WATCHLIST_SOURCES` updates. Set `type` to `subscribe`, `topic` to `watchlist:sources:callers`, and optionally provide live-cursor parameters.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistSourcesCallersCommand {
    /// Optional parameters for the `watchlist:sources:callers` subscription. Provide optional `startCursor`, `endCursor`, and `search` values. Cursors must be valid for the caller-source topic. `search` is trimmed, and omitted, `null`, empty, or whitespace-only values disable filtering.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistSourcesLivecursorParams>,
    /// Optional client-supplied correlation identifier for the subscribe request. When provided, it is echoed in the `subscribed` acknowledgement and subscribe errors; when omitted, those responses do not include it.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeWatchlistSourcesCallersCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeWatchlistSourcesCallersCommandType,
}

impl WsSubscribeWatchlistSourcesCallersCommand {
    pub fn builder() -> WsSubscribeWatchlistSourcesCallersCommandBuilder {
        <WsSubscribeWatchlistSourcesCallersCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistSourcesCallersCommandBuilder {
    params: Option<WatchlistSourcesLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistSourcesCallersCommandTopic>,
    r#type: Option<WsSubscribeWatchlistSourcesCallersCommandType>,
}

impl WsSubscribeWatchlistSourcesCallersCommandBuilder {
    pub fn params(mut self, value: WatchlistSourcesLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistSourcesCallersCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistSourcesCallersCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistSourcesCallersCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistSourcesCallersCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistSourcesCallersCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistSourcesCallersCommand, BuildError> {
        Ok(WsSubscribeWatchlistSourcesCallersCommand {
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
