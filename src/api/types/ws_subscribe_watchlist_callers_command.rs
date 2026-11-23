pub use crate::prelude::*;

/// WebSocket command to subscribe to the public caller watchlist feed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistCallersCommand {
    /// Filters and cursor boundaries for the `watchlist:callers` feed. Omit this field, send `null`, or send an empty object for an unfiltered live window; `startCursor` requires `endCursor` and requests a fixed window, while `endCursor` without `startCursor` requests a live window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistLivecursorParams>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. No format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic. Set this value to `watchlist:callers`.
    pub topic: WsSubscribeWatchlistCallersCommandTopic,
    /// Command action. Set this value to `subscribe`.
    pub r#type: WsSubscribeWatchlistCallersCommandType,
}

impl WsSubscribeWatchlistCallersCommand {
    pub fn builder() -> WsSubscribeWatchlistCallersCommandBuilder {
        <WsSubscribeWatchlistCallersCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistCallersCommandBuilder {
    params: Option<WatchlistLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistCallersCommandTopic>,
    r#type: Option<WsSubscribeWatchlistCallersCommandType>,
}

impl WsSubscribeWatchlistCallersCommandBuilder {
    pub fn params(mut self, value: WatchlistLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistCallersCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistCallersCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistCallersCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistCallersCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistCallersCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistCallersCommand, BuildError> {
        Ok(WsSubscribeWatchlistCallersCommand {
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
