pub use crate::prelude::*;

/// WebSocket command to subscribe to the token-scoped watchlist feed for a specified chain and token address.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTokenFeedCommand {
    /// Optional cursor window for replaying token-feed events. Provide both `startCursor` and `endCursor` to request a fixed window. Both cursors must be valid, matching token-feed cursors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<LivecursorWindowParams>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. No format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Token feed topic in the form `token:{chain}:{address}:feed`. The chain must be `SOL` or `RH`, and the address cannot contain a colon.
    pub topic: String,
    /// Subscription command operation.
    pub r#type: WsSubscribeTokenFeedCommandType,
}

impl WsSubscribeTokenFeedCommand {
    pub fn builder() -> WsSubscribeTokenFeedCommandBuilder {
        <WsSubscribeTokenFeedCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTokenFeedCommandBuilder {
    params: Option<LivecursorWindowParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTokenFeedCommandType>,
}

impl WsSubscribeTokenFeedCommandBuilder {
    pub fn params(mut self, value: LivecursorWindowParams) -> Self {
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

    pub fn r#type(mut self, value: WsSubscribeTokenFeedCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTokenFeedCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTokenFeedCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTokenFeedCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTokenFeedCommand, BuildError> {
        Ok(WsSubscribeTokenFeedCommand {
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
