pub use crate::prelude::*;

/// WebSocket command to subscribe to the live feed for one of the authenticated user's watchlist lists.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistListsIdCommand {
    /// Optional parameters for the selected saved-list watchlist's live feed. Provide cursor bounds and filters for chains (`SOL`), inclusive USD price or market-cap bounds, inclusive ATH-multiplier bounds, and `swapType` (`BUY` or `SELL`). An `endCursor` alone anchors a live window. Cursors are opaque and must match this topic and its filters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistSourceLivecursorParams>,
    /// Optional client-supplied string echoed unchanged as `requestId` in the `subscribed` acknowledgement or subscription error. Any string is accepted; no format or uniqueness is required. The legacy `request_id` input name is also accepted.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Authenticated watchlist list topic in the form `watchlist:lists:{id}`, where `{id}` is the list UUID. The list must belong to the authenticated user; a foreign or unknown list is rejected when subscribing.
    pub topic: String,
    /// Set to `subscribe` to create the WebSocket subscription.
    pub r#type: WsSubscribeWatchlistListsIdCommandType,
}

impl WsSubscribeWatchlistListsIdCommand {
    pub fn builder() -> WsSubscribeWatchlistListsIdCommandBuilder {
        <WsSubscribeWatchlistListsIdCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistListsIdCommandBuilder {
    params: Option<WatchlistSourceLivecursorParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeWatchlistListsIdCommandType>,
}

impl WsSubscribeWatchlistListsIdCommandBuilder {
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

    pub fn r#type(mut self, value: WsSubscribeWatchlistListsIdCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistListsIdCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistListsIdCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistListsIdCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistListsIdCommand, BuildError> {
        Ok(WsSubscribeWatchlistListsIdCommand {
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
