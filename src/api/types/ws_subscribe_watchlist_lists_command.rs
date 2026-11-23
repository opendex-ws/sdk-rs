pub use crate::prelude::*;

/// Subscribe to live watchlist call and update events for the authenticated user's list sources.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistListsCommand {
    /// Optional cursor bounds and filters for the authenticated `watchlist:lists` subscription. Omit it or set it to `null` to subscribe without cursor bounds or filters; otherwise provide any of `startCursor`, `endCursor`, `minPrice`, `maxPrice`, `minMultiplier`, `maxMultiplier`, `minMarketcap`, `maxMarketcap`, `chains`, `swapType`, and `callerIds`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistLivecursorParams>,
    /// Optional client-supplied identifier echoed in the server's `subscribed` acknowledgement or control-message `error` response for this subscription. If omitted, the corresponding response omits `requestId`.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// WebSocket topic to subscribe to; must be `watchlist:lists`.
    pub topic: WsSubscribeWatchlistListsCommandTopic,
    /// Command type.
    pub r#type: WsSubscribeWatchlistListsCommandType,
}

impl WsSubscribeWatchlistListsCommand {
    pub fn builder() -> WsSubscribeWatchlistListsCommandBuilder {
        <WsSubscribeWatchlistListsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistListsCommandBuilder {
    params: Option<WatchlistLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistListsCommandTopic>,
    r#type: Option<WsSubscribeWatchlistListsCommandType>,
}

impl WsSubscribeWatchlistListsCommandBuilder {
    pub fn params(mut self, value: WatchlistLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistListsCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistListsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistListsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistListsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistListsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistListsCommand, BuildError> {
        Ok(WsSubscribeWatchlistListsCommand {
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
