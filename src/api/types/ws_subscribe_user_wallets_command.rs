pub use crate::prelude::*;

/// Authenticated WebSocket command that subscribes the connection to wallet balance updates for the authenticated user. Set `type` to `subscribe` and `topic` to `user:wallets`; the server emits `USER_BALANCE`, `USER_DEPOSIT`, and `USER_WITHDRAW` events.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeUserWalletsCommand {
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. The legacy `request_id` spelling is also accepted; no format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeUserWalletsCommandTopic,
    /// Command action.
    pub r#type: WsSubscribeUserWalletsCommandType,
}

impl WsSubscribeUserWalletsCommand {
    pub fn builder() -> WsSubscribeUserWalletsCommandBuilder {
        <WsSubscribeUserWalletsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeUserWalletsCommandBuilder {
    request_id: Option<String>,
    topic: Option<WsSubscribeUserWalletsCommandTopic>,
    r#type: Option<WsSubscribeUserWalletsCommandType>,
}

impl WsSubscribeUserWalletsCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeUserWalletsCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeUserWalletsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeUserWalletsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeUserWalletsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeUserWalletsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeUserWalletsCommand, BuildError> {
        Ok(WsSubscribeUserWalletsCommand {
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
