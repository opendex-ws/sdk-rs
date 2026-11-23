pub use crate::prelude::*;

/// Subscribe an authenticated WebSocket connection to live wallet watchlist source updates. Set `type` to `subscribe` and `topic` to `watchlist:sources:wallets`; optionally provide `params` for source search or cursor pagination.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistSourcesWalletsCommand {
    /// Optional subscription parameters. Set `startCursor` and `endCursor` to select a fixed source window, or set `search` to filter sources by name. `search` is trimmed; empty or `null` values are ignored. Wallet source subscriptions require authentication.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistSourcesLivecursorParams>,
    /// Optional client-supplied identifier echoed in the `subscribed` acknowledgement or an error response for this subscription request. Omit it when request correlation is not needed.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic. Wallet source subscriptions require authentication.
    pub topic: WsSubscribeWatchlistSourcesWalletsCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeWatchlistSourcesWalletsCommandType,
}

impl WsSubscribeWatchlistSourcesWalletsCommand {
    pub fn builder() -> WsSubscribeWatchlistSourcesWalletsCommandBuilder {
        <WsSubscribeWatchlistSourcesWalletsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistSourcesWalletsCommandBuilder {
    params: Option<WatchlistSourcesLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistSourcesWalletsCommandTopic>,
    r#type: Option<WsSubscribeWatchlistSourcesWalletsCommandType>,
}

impl WsSubscribeWatchlistSourcesWalletsCommandBuilder {
    pub fn params(mut self, value: WatchlistSourcesLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistSourcesWalletsCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistSourcesWalletsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistSourcesWalletsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistSourcesWalletsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistSourcesWalletsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistSourcesWalletsCommand, BuildError> {
        Ok(WsSubscribeWatchlistSourcesWalletsCommand {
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
