pub use crate::prelude::*;

/// Command to authenticate and subscribe to the `watchlist:sources:lists` WebSocket topic for live saved-list source updates.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistSourcesListsCommand {
    /// Optional parameters for the authenticated `watchlist:sources:lists` subscription. Send only `startCursor`, `endCursor`, and/or `search`. `search` is trimmed and performs case-insensitive substring matching on source names, while a blank value has no effect. `startCursor` and `endCursor` are opaque source-catalog cursors. Without `startCursor`, the subscription remains live.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistSourcesLivecursorParams>,
    /// Optional client-supplied correlation identifier. When provided, the server echoes it in the subscription acknowledgement and in errors for this request.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeWatchlistSourcesListsCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeWatchlistSourcesListsCommandType,
}

impl WsSubscribeWatchlistSourcesListsCommand {
    pub fn builder() -> WsSubscribeWatchlistSourcesListsCommandBuilder {
        <WsSubscribeWatchlistSourcesListsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistSourcesListsCommandBuilder {
    params: Option<WatchlistSourcesLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistSourcesListsCommandTopic>,
    r#type: Option<WsSubscribeWatchlistSourcesListsCommandType>,
}

impl WsSubscribeWatchlistSourcesListsCommandBuilder {
    pub fn params(mut self, value: WatchlistSourcesLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistSourcesListsCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistSourcesListsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistSourcesListsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistSourcesListsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistSourcesListsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistSourcesListsCommand, BuildError> {
        Ok(WsSubscribeWatchlistSourcesListsCommand {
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
