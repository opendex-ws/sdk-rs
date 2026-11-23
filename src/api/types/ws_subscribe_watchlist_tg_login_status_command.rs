pub use crate::prelude::*;

/// WebSocket command for an authenticated client to subscribe to its Telegram login-status updates on `watchlist:tg_login_status`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistTgLoginStatusCommand {
    /// Optional client-supplied identifier echoed in the subscription acknowledgement or subscription error response.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic. Use `watchlist:tg_login_status` for the authenticated user's Telegram login-status updates.
    pub topic: WsSubscribeWatchlistTgLoginStatusCommandTopic,
    /// Command type.
    pub r#type: WsSubscribeWatchlistTgLoginStatusCommandType,
}

impl WsSubscribeWatchlistTgLoginStatusCommand {
    pub fn builder() -> WsSubscribeWatchlistTgLoginStatusCommandBuilder {
        <WsSubscribeWatchlistTgLoginStatusCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistTgLoginStatusCommandBuilder {
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistTgLoginStatusCommandTopic>,
    r#type: Option<WsSubscribeWatchlistTgLoginStatusCommandType>,
}

impl WsSubscribeWatchlistTgLoginStatusCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistTgLoginStatusCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistTgLoginStatusCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistTgLoginStatusCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistTgLoginStatusCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistTgLoginStatusCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistTgLoginStatusCommand, BuildError> {
        Ok(WsSubscribeWatchlistTgLoginStatusCommand {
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
