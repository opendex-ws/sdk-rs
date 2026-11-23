pub use crate::prelude::*;

/// WebSocket command that subscribes an authenticated connection to live updates for the user page. Set `type` to `subscribe` and `topic` to `page:user`; omit `params` for the default user-page sources or provide a `UserPageRequest` object.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribePageUserCommand {
    /// Optional user-page source parameters. Omit it or set it to `null` to use the default empty `UserPageRequest`; otherwise, provide a `UserPageRequest` object. Unknown fields are rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<UserPageRequest>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. The legacy `request_id` spelling is also accepted; no format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic for live updates to the authenticated user page, including user profile, wallet, favourites, settings, referral code, and commissions summary. The connection must be authenticated or the subscription is rejected.
    pub topic: WsSubscribePageUserCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribePageUserCommandType,
}

impl WsSubscribePageUserCommand {
    pub fn builder() -> WsSubscribePageUserCommandBuilder {
        <WsSubscribePageUserCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribePageUserCommandBuilder {
    params: Option<UserPageRequest>,
    request_id: Option<String>,
    topic: Option<WsSubscribePageUserCommandTopic>,
    r#type: Option<WsSubscribePageUserCommandType>,
}

impl WsSubscribePageUserCommandBuilder {
    pub fn params(mut self, value: UserPageRequest) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribePageUserCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribePageUserCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribePageUserCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribePageUserCommandBuilder::topic)
    /// - [`r#type`](WsSubscribePageUserCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribePageUserCommand, BuildError> {
        Ok(WsSubscribePageUserCommand {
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
