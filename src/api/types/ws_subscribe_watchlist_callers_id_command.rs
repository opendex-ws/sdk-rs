pub use crate::prelude::*;

/// WebSocket command for subscribing to the live watchlist feed for a specific caller source. Set `topic` to `watchlist:callers:{id}` and optionally provide cursor bounds or feed filters in `params`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistCallersIdCommand {
    /// Optional filters and livecursor boundaries for the selected caller-source feed. Omit this field, send `null`, or send an empty object for unfiltered live delivery; supported filters include chains, `swapType` (`BUY` or `SELL`), USD price and market-cap bounds, and ATH-multiplier bounds. `endCursor` anchors live delivery. `startCursor` must be paired with it to select a fixed range. Cursors must match the caller source and filters and satisfy ordering and server range limits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistSourceLivecursorParams>,
    /// Optional client-supplied string echoed unchanged as `requestId` in the subscription confirmation or subscription error response. It is omitted when not supplied; no format or uniqueness validation is applied.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Caller source topic in the form `watchlist:callers:{id}`. Replace `{id}` with a non-empty identifier that does not contain a colon, such as `watchlist:callers:alpha-calls`.
    pub topic: String,
    /// Command type.
    pub r#type: WsSubscribeWatchlistCallersIdCommandType,
}

impl WsSubscribeWatchlistCallersIdCommand {
    pub fn builder() -> WsSubscribeWatchlistCallersIdCommandBuilder {
        <WsSubscribeWatchlistCallersIdCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistCallersIdCommandBuilder {
    params: Option<WatchlistSourceLivecursorParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeWatchlistCallersIdCommandType>,
}

impl WsSubscribeWatchlistCallersIdCommandBuilder {
    pub fn params(mut self, value: WatchlistSourceLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistCallersIdCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistCallersIdCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistCallersIdCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistCallersIdCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistCallersIdCommand, BuildError> {
        Ok(WsSubscribeWatchlistCallersIdCommand {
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
