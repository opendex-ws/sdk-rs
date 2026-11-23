pub use crate::prelude::*;

/// WebSocket command to subscribe an authenticated client to the Telegram watchlist feed on topic `watchlist:tg`. The optional `params` selects filters and a cursor window; omit it or set it to `null` for the default live window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistTgCommand {
    /// Parameters for the authenticated `watchlist:tg` WebSocket live-window subscription. An object may specify cursors, caller IDs, supported chains, `swapType` (`BUY` or `SELL`), and inclusive price, market-cap, or since-call ATH-multiple bounds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistLivecursorParams>,
    /// Optional opaque client-provided identifier echoed in the `subscribed` acknowledgment or an error response for this subscription request. If omitted, no request identifier is included; it is not used as the subscription ID.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// WebSocket topic to subscribe to; must be `watchlist:tg`.
    pub topic: WsSubscribeWatchlistTgCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeWatchlistTgCommandType,
}

impl WsSubscribeWatchlistTgCommand {
    pub fn builder() -> WsSubscribeWatchlistTgCommandBuilder {
        <WsSubscribeWatchlistTgCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistTgCommandBuilder {
    params: Option<WatchlistLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistTgCommandTopic>,
    r#type: Option<WsSubscribeWatchlistTgCommandType>,
}

impl WsSubscribeWatchlistTgCommandBuilder {
    pub fn params(mut self, value: WatchlistLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistTgCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistTgCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistTgCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistTgCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistTgCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistTgCommand, BuildError> {
        Ok(WsSubscribeWatchlistTgCommand {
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
