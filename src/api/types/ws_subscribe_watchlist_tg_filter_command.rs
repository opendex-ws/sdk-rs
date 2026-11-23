pub use crate::prelude::*;

/// WebSocket command to subscribe to the live watchlist feed for a specific Telegram filter.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistTgFilterCommand {
    /// Optional cursors and watchlist filters for the Telegram watchlist subscription. Omit it or set it to `null` to use the initial unfiltered window; `startCursor` requires `endCursor`, and invalid types, unknown fields, or cursor or filter values cause a subscription error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistSourceLivecursorParams>,
    /// Optional client-supplied string used to correlate this command with its `subscribed` acknowledgement or an error response. It is echoed unchanged when present, with no format or uniqueness requirement.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Telegram filter watchlist topic in the form `watchlist:tg:{filterId}`, where `{filterId}` identifies the filter. Joining the topic requires authentication and ownership of the filter.
    pub topic: String,
    /// Must be `subscribe` to request a subscription to the specified Telegram watchlist-filter topic.
    pub r#type: WsSubscribeWatchlistTgFilterCommandType,
}

impl WsSubscribeWatchlistTgFilterCommand {
    pub fn builder() -> WsSubscribeWatchlistTgFilterCommandBuilder {
        <WsSubscribeWatchlistTgFilterCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistTgFilterCommandBuilder {
    params: Option<WatchlistSourceLivecursorParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeWatchlistTgFilterCommandType>,
}

impl WsSubscribeWatchlistTgFilterCommandBuilder {
    pub fn params(mut self, value: WatchlistSourceLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistTgFilterCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistTgFilterCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistTgFilterCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistTgFilterCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistTgFilterCommand, BuildError> {
        Ok(WsSubscribeWatchlistTgFilterCommand {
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
