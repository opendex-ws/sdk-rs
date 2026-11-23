pub use crate::prelude::*;

/// WebSocket command that subscribes an authenticated client to live watchlist events for one owned wallet source.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistWalletsIdCommand {
    /// Optional filters and livecursor boundaries for the wallet-source watchlist subscription. Omit it or set it to `null` for an unfiltered live subscription; `startCursor` requires `endCursor`, and invalid filters or cursors cause an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistSourceLivecursorParams>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. The legacy `request_id` spelling is also accepted; no format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Authenticated subscription topic for one wallet source, formatted as `watchlist:wallets:{id}`, where `{id}` is the wallet source UUID. The source must belong to the authenticated user; an invalid or foreign source is rejected, and no subscription is created.
    pub topic: String,
    /// Set to `subscribe` to request a subscription.
    pub r#type: WsSubscribeWatchlistWalletsIdCommandType,
}

impl WsSubscribeWatchlistWalletsIdCommand {
    pub fn builder() -> WsSubscribeWatchlistWalletsIdCommandBuilder {
        <WsSubscribeWatchlistWalletsIdCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistWalletsIdCommandBuilder {
    params: Option<WatchlistSourceLivecursorParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeWatchlistWalletsIdCommandType>,
}

impl WsSubscribeWatchlistWalletsIdCommandBuilder {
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

    pub fn r#type(mut self, value: WsSubscribeWatchlistWalletsIdCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistWalletsIdCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistWalletsIdCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistWalletsIdCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistWalletsIdCommand, BuildError> {
        Ok(WsSubscribeWatchlistWalletsIdCommand {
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
