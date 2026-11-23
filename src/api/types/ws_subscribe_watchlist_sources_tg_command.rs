pub use crate::prelude::*;

/// Authenticated WebSocket command for subscribing to Telegram watchlist source data on `watchlist:sources:tg`. A successful subscription returns a `subId` and delivers `WATCHLIST_SOURCES` data frames.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistSourcesTgCommand {
    /// Optional parameters for the authenticated `watchlist:sources:tg` subscription. Provide `startCursor`, `endCursor`, and/or `search`. Blank `search` disables filtering, and unknown or invalid parameters cause the subscription to fail.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistSourcesLivecursorParams>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. No format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Set to `watchlist:sources:tg` to subscribe to this topic.
    pub topic: WsSubscribeWatchlistSourcesTgCommandTopic,
    /// Set to `subscribe` to subscribe to the specified topic.
    pub r#type: WsSubscribeWatchlistSourcesTgCommandType,
}

impl WsSubscribeWatchlistSourcesTgCommand {
    pub fn builder() -> WsSubscribeWatchlistSourcesTgCommandBuilder {
        <WsSubscribeWatchlistSourcesTgCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistSourcesTgCommandBuilder {
    params: Option<WatchlistSourcesLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistSourcesTgCommandTopic>,
    r#type: Option<WsSubscribeWatchlistSourcesTgCommandType>,
}

impl WsSubscribeWatchlistSourcesTgCommandBuilder {
    pub fn params(mut self, value: WatchlistSourcesLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistSourcesTgCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistSourcesTgCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistSourcesTgCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistSourcesTgCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistSourcesTgCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistSourcesTgCommand, BuildError> {
        Ok(WsSubscribeWatchlistSourcesTgCommand {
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
