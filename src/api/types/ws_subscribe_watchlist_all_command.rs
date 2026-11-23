pub use crate::prelude::*;

/// WebSocket command that subscribes to the global watchlist live feed. Set `type` to `subscribe` and `topic` to `watchlist:all`; optionally provide watchlist filters or livecursor bounds in `params`. Use `requestId` to correlate the server response.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistAllCommand {
    /// Optional watchlist filters and cursor bounds. Send an object matching `WatchlistLivecursorParams` to apply filters or resume from cursors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistLivecursorParams>,
    /// Optional client-defined string echoed as `requestId` in the server's subscription acknowledgment or error response.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeWatchlistAllCommandTopic,
    /// Command action.
    pub r#type: WsSubscribeWatchlistAllCommandType,
}

impl WsSubscribeWatchlistAllCommand {
    pub fn builder() -> WsSubscribeWatchlistAllCommandBuilder {
        <WsSubscribeWatchlistAllCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistAllCommandBuilder {
    params: Option<WatchlistLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistAllCommandTopic>,
    r#type: Option<WsSubscribeWatchlistAllCommandType>,
}

impl WsSubscribeWatchlistAllCommandBuilder {
    pub fn params(mut self, value: WatchlistLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistAllCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistAllCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistAllCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistAllCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistAllCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistAllCommand, BuildError> {
        Ok(WsSubscribeWatchlistAllCommand {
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
