pub use crate::prelude::*;

/// WebSocket command to subscribe to the all-source watchlist ranking stream (`watchlist:ranking:all`). Parameters are optional and may be omitted or set to `null`; an optional `requestId` is echoed in the acknowledgement or an error.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribeWatchlistRankingAllCommand {
    /// Optional configuration for the `watchlist:ranking:all` subscription. Omit `params`, send `null`, or send `{}` to use a live 30-day window with `performanceScore` ranking in descending order. Supported timeframes are `1d`, `3d`, `7d`, and `30d`; ranking metrics are `performanceScore`, `winRatePct`, `totalCalls`, `averageMultiplier`, and `highestMultiplier`; sort directions are `asc` and `desc`. Cursors must be valid encoded cursors. Optional bounds are inclusive: percentages range from 0 through 100, total calls from 0 through 2,147,483,647, and performance scores from 0 through 30. Omitted or `null` bounds are unset, and each minimum must not exceed its corresponding maximum. Omit enum fields instead of sending `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistRankingLivecursorParams>,
    /// Optional client-supplied string echoed as `requestId` in the `subscribed` acknowledgement or subscription error response. It is omitted from the response when not supplied, and has no format or uniqueness validation.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic. Set to `watchlist:ranking:all`.
    pub topic: WsSubscribeWatchlistRankingAllCommandTopic,
    /// Command type. Set to `subscribe` to request a subscription.
    pub r#type: WsSubscribeWatchlistRankingAllCommandType,
}

impl WsSubscribeWatchlistRankingAllCommand {
    pub fn builder() -> WsSubscribeWatchlistRankingAllCommandBuilder {
        <WsSubscribeWatchlistRankingAllCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistRankingAllCommandBuilder {
    params: Option<WatchlistRankingLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistRankingAllCommandTopic>,
    r#type: Option<WsSubscribeWatchlistRankingAllCommandType>,
}

impl WsSubscribeWatchlistRankingAllCommandBuilder {
    pub fn params(mut self, value: WatchlistRankingLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistRankingAllCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistRankingAllCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistRankingAllCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistRankingAllCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistRankingAllCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistRankingAllCommand, BuildError> {
        Ok(WsSubscribeWatchlistRankingAllCommand {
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
