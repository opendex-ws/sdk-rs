pub use crate::prelude::*;

/// WebSocket command that subscribes to the `watchlist:sources:all` live source catalog. Send `type: "subscribe"` and `topic: "watchlist:sources:all"`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistSourcesAllCommand {
    /// Optional subscription parameters. Send `startCursor`, `endCursor`, and/or `search`; unknown parameters are rejected. The all-sources topic supports anonymous and authenticated scopes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistSourcesLivecursorParams>,
    /// Optional client-supplied correlation identifier. The server echoes it in the `subscribed` acknowledgement and in errors for this subscription request. Any string is accepted, including an empty string; `request_id` is also accepted as an input alias.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeWatchlistSourcesAllCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeWatchlistSourcesAllCommandType,
}

impl WsSubscribeWatchlistSourcesAllCommand {
    pub fn builder() -> WsSubscribeWatchlistSourcesAllCommandBuilder {
        <WsSubscribeWatchlistSourcesAllCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistSourcesAllCommandBuilder {
    params: Option<WatchlistSourcesLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistSourcesAllCommandTopic>,
    r#type: Option<WsSubscribeWatchlistSourcesAllCommandType>,
}

impl WsSubscribeWatchlistSourcesAllCommandBuilder {
    pub fn params(mut self, value: WatchlistSourcesLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistSourcesAllCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistSourcesAllCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistSourcesAllCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistSourcesAllCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistSourcesAllCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistSourcesAllCommand, BuildError> {
        Ok(WsSubscribeWatchlistSourcesAllCommand {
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
