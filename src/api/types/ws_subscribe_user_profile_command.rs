pub use crate::prelude::*;

/// Command to subscribe an authenticated WebSocket connection to the `user:profile` topic for profile updates.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeUserProfileCommand {
    /// Optional client-supplied identifier echoed unchanged in the subscription acknowledgement or subscription error.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscribe to profile events for the authenticated user. Use the literal value `user:profile`; WebSocket authentication is required, and updates are delivered as `USER_PROFILE` events.
    pub topic: WsSubscribeUserProfileCommandTopic,
    /// Command type for starting a WebSocket subscription.
    pub r#type: WsSubscribeUserProfileCommandType,
}

impl WsSubscribeUserProfileCommand {
    pub fn builder() -> WsSubscribeUserProfileCommandBuilder {
        <WsSubscribeUserProfileCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeUserProfileCommandBuilder {
    request_id: Option<String>,
    topic: Option<WsSubscribeUserProfileCommandTopic>,
    r#type: Option<WsSubscribeUserProfileCommandType>,
}

impl WsSubscribeUserProfileCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeUserProfileCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeUserProfileCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeUserProfileCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeUserProfileCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeUserProfileCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeUserProfileCommand, BuildError> {
        Ok(WsSubscribeUserProfileCommand {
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
