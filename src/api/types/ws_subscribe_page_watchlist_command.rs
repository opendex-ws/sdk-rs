pub use crate::prelude::*;

/// WebSocket command that subscribes the connection to live updates for the watchlist page. Set `topic` to `page:watchlist`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribePageWatchlistCommand {
    /// Optional watchlist page parameters. Send a `WatchlistPageRequest` object with per-source filters and cursors under `sources`; omitted source entries use their defaults rather than disabling those sources. Supplying `sources.tgChatSenders` or `sources.tgChatTopics` with a `chatId` adds the corresponding authenticated chat-catalog stream. Invalid shapes, values, or unknown fields return an `error` response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistPageRequest>,
    /// Optional client-supplied correlation string. When provided, it is echoed as `requestId` in the subscription's `subscribed` acknowledgement or `error` response. Use the returned `subId`, not this value, to manage the subscription later.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribePageWatchlistCommandTopic,
    /// Command type.
    pub r#type: WsSubscribePageWatchlistCommandType,
}

impl WsSubscribePageWatchlistCommand {
    pub fn builder() -> WsSubscribePageWatchlistCommandBuilder {
        <WsSubscribePageWatchlistCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribePageWatchlistCommandBuilder {
    params: Option<WatchlistPageRequest>,
    request_id: Option<String>,
    topic: Option<WsSubscribePageWatchlistCommandTopic>,
    r#type: Option<WsSubscribePageWatchlistCommandType>,
}

impl WsSubscribePageWatchlistCommandBuilder {
    pub fn params(mut self, value: WatchlistPageRequest) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribePageWatchlistCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribePageWatchlistCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribePageWatchlistCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribePageWatchlistCommandBuilder::topic)
    /// - [`r#type`](WsSubscribePageWatchlistCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribePageWatchlistCommand, BuildError> {
        Ok(WsSubscribePageWatchlistCommand {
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
