pub use crate::prelude::*;

/// WebSocket command that subscribes to public caller-ranking updates on `watchlist:ranking:callers`. The server sends `WATCHLIST_RANKING` snapshots containing the complete caller-ranking window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribeWatchlistRankingCallersCommand {
    /// Optional cursor and ranking controls for the `watchlist:ranking:callers` subscription. Omit it or set it to `null` for a live subscription with a `30d` timeframe, ranking by `performanceScore` in descending order; an object may specify opaque `startCursor` and `endCursor` values, `timeframe` (`1d`, `3d`, `7d`, or `30d`), `rankBy` (`performanceScore`, `winRatePct`, `totalCalls`, `averageMultiplier`, or `highestMultiplier`), `orderBy` (`asc` or `desc`), and inclusive bounds for win rate (0–100 percentage points), total calls (0–2,147,483,647), and performance score (0–30). Omitted or `null` bounds apply no filter. Win-rate and call-count bounds use the selected timeframe; performance-score bounds are independent of timeframe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistRankingLivecursorParams>,
    /// Optional client-supplied correlation identifier. The server echoes it in the `subscribed` acknowledgement or a subscription `error`; if omitted, the response omits `requestId`.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// WebSocket subscription topic for watchlist ranking callers.
    pub topic: WsSubscribeWatchlistRankingCallersCommandTopic,
    /// Subscription command type for the `watchlist:ranking:callers` WebSocket topic.
    pub r#type: WsSubscribeWatchlistRankingCallersCommandType,
}

impl WsSubscribeWatchlistRankingCallersCommand {
    pub fn builder() -> WsSubscribeWatchlistRankingCallersCommandBuilder {
        <WsSubscribeWatchlistRankingCallersCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistRankingCallersCommandBuilder {
    params: Option<WatchlistRankingLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistRankingCallersCommandTopic>,
    r#type: Option<WsSubscribeWatchlistRankingCallersCommandType>,
}

impl WsSubscribeWatchlistRankingCallersCommandBuilder {
    pub fn params(mut self, value: WatchlistRankingLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistRankingCallersCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistRankingCallersCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistRankingCallersCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistRankingCallersCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistRankingCallersCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistRankingCallersCommand, BuildError> {
        Ok(WsSubscribeWatchlistRankingCallersCommand {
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
