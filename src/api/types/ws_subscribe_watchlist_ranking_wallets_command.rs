pub use crate::prelude::*;

/// WebSocket command for subscribing an authenticated connection to live wallet watchlist ranking updates. Set `type` to `subscribe` and `topic` to `watchlist:ranking:wallets`; optionally include `params` for ranking filters or cursor pagination.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribeWatchlistRankingWalletsCommand {
    /// Optional ranking filters and cursor-pagination parameters. Send an object matching `WatchlistRankingLivecursorParams`, or omit it or set it to `null` to use the defaults: timeframe `30d`, `rankBy` `performanceScore`, and `orderBy` `desc`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistRankingLivecursorParams>,
    /// Optional client-supplied identifier. When provided, the server echoes it in the subscription acknowledgment or error so the client can correlate the response with this command.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic. On an authenticated connection, use the fixed value `watchlist:ranking:wallets` to receive live wallet ranking updates as `WATCHLIST_RANKING` events.
    pub topic: WsSubscribeWatchlistRankingWalletsCommandTopic,
    /// WebSocket command type. Use the fixed value `subscribe` to request a subscription.
    pub r#type: WsSubscribeWatchlistRankingWalletsCommandType,
}

impl WsSubscribeWatchlistRankingWalletsCommand {
    pub fn builder() -> WsSubscribeWatchlistRankingWalletsCommandBuilder {
        <WsSubscribeWatchlistRankingWalletsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistRankingWalletsCommandBuilder {
    params: Option<WatchlistRankingLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistRankingWalletsCommandTopic>,
    r#type: Option<WsSubscribeWatchlistRankingWalletsCommandType>,
}

impl WsSubscribeWatchlistRankingWalletsCommandBuilder {
    pub fn params(mut self, value: WatchlistRankingLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistRankingWalletsCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistRankingWalletsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistRankingWalletsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistRankingWalletsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistRankingWalletsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistRankingWalletsCommand, BuildError> {
        Ok(WsSubscribeWatchlistRankingWalletsCommand {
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
