pub use crate::prelude::*;

/// Authenticated WebSocket command that subscribes to live updates for wallet-based watchlist sources. Send `type: "subscribe"` with `topic: "watchlist:wallets"`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistWalletsCommand {
    /// Optional filters and cursor boundaries for the authenticated `watchlist:wallets` live subscription. Omit it or set it to `null` to use the default live window at the current head. `startCursor` requires `endCursor`; invalid parameters return a subscription error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistLivecursorParams>,
    /// Optional client-supplied string echoed as `requestId` in the `subscribed` acknowledgement or subscription error for this command. It does not affect subscription processing.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeWatchlistWalletsCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeWatchlistWalletsCommandType,
}

impl WsSubscribeWatchlistWalletsCommand {
    pub fn builder() -> WsSubscribeWatchlistWalletsCommandBuilder {
        <WsSubscribeWatchlistWalletsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistWalletsCommandBuilder {
    params: Option<WatchlistLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistWalletsCommandTopic>,
    r#type: Option<WsSubscribeWatchlistWalletsCommandType>,
}

impl WsSubscribeWatchlistWalletsCommandBuilder {
    pub fn params(mut self, value: WatchlistLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistWalletsCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistWalletsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistWalletsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistWalletsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistWalletsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistWalletsCommand, BuildError> {
        Ok(WsSubscribeWatchlistWalletsCommand {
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
