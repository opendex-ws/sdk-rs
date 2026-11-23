pub use crate::prelude::*;

/// Authenticated WebSocket command that subscribes the connection to live ranking updates for user watchlist lists. Set `type` to `subscribe` and `topic` to `watchlist:ranking:lists`; optionally provide `params` for ranking filters or cursor pagination.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribeWatchlistRankingListsCommand {
    /// Optional ranking filters and cursor pagination parameters. Provide an object matching `WatchlistRankingLivecursorParams`, or omit it or set it to `null` for an unfiltered ranking window. Supported parameters include cursors, timeframe, ranking and ordering choices, and metric range filters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistRankingLivecursorParams>,
    /// Optional client-supplied identifier for correlating this subscribe command with the server's `subscribed` acknowledgement or an error response. When supplied, the server echoes it in those control messages.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Fixed topic selecting authenticated live ranking updates for user watchlist lists. Set this value to `watchlist:ranking:lists`.
    pub topic: WsSubscribeWatchlistRankingListsCommandTopic,
    /// Fixed WebSocket command type requesting a subscription. Set this value to `subscribe`.
    pub r#type: WsSubscribeWatchlistRankingListsCommandType,
}

impl WsSubscribeWatchlistRankingListsCommand {
    pub fn builder() -> WsSubscribeWatchlistRankingListsCommandBuilder {
        <WsSubscribeWatchlistRankingListsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistRankingListsCommandBuilder {
    params: Option<WatchlistRankingLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistRankingListsCommandTopic>,
    r#type: Option<WsSubscribeWatchlistRankingListsCommandType>,
}

impl WsSubscribeWatchlistRankingListsCommandBuilder {
    pub fn params(mut self, value: WatchlistRankingLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistRankingListsCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistRankingListsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistRankingListsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistRankingListsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistRankingListsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistRankingListsCommand, BuildError> {
        Ok(WsSubscribeWatchlistRankingListsCommand {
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
