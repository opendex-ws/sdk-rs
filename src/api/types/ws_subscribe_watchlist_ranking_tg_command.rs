pub use crate::prelude::*;

/// Authenticated WebSocket command for subscribing to live ranking updates from Telegram watchlist sources. Send `type: "subscribe"` and `topic: "watchlist:ranking:tg"`; optionally include ranking filters and cursor bounds in `params`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribeWatchlistRankingTgCommand {
    /// Optional ranking filters and live-cursor pagination parameters for `watchlist:ranking:tg`. Omit it or set it to `null` to use `timeframe: "30d"`, `rankBy: "performanceScore"`, and `orderBy: "desc"`; otherwise send an object with supported enum values and numeric minimum and maximum filters. Win-rate and total-call filters use the selected timeframe, while performance-score filters use the overall performance score. `startCursor` requires `endCursor`; invalid cursors, unknown fields, unsupported values, malformed values, or `totalCalls` values above 2,147,483,647 are rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistRankingLivecursorParams>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. No format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Set to the fixed value `watchlist:ranking:tg` to subscribe to Telegram-source ranking updates. This topic requires an authenticated WebSocket connection.
    pub topic: WsSubscribeWatchlistRankingTgCommandTopic,
    /// Set to the fixed value `subscribe` to request this WebSocket subscription.
    pub r#type: WsSubscribeWatchlistRankingTgCommandType,
}

impl WsSubscribeWatchlistRankingTgCommand {
    pub fn builder() -> WsSubscribeWatchlistRankingTgCommandBuilder {
        <WsSubscribeWatchlistRankingTgCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistRankingTgCommandBuilder {
    params: Option<WatchlistRankingLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistRankingTgCommandTopic>,
    r#type: Option<WsSubscribeWatchlistRankingTgCommandType>,
}

impl WsSubscribeWatchlistRankingTgCommandBuilder {
    pub fn params(mut self, value: WatchlistRankingLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistRankingTgCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistRankingTgCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistRankingTgCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistRankingTgCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistRankingTgCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistRankingTgCommand, BuildError> {
        Ok(WsSubscribeWatchlistRankingTgCommand {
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
