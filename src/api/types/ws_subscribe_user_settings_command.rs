pub use crate::prelude::*;

/// Subscribe to the authenticated user's settings stream.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeUserSettingsCommand {
    /// Optional client-supplied identifier for correlating this subscription request. When provided, the server echoes it in the `subscribed` acknowledgement or subscription error. When omitted, `requestId` is omitted from the response.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeUserSettingsCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeUserSettingsCommandType,
}

impl WsSubscribeUserSettingsCommand {
    pub fn builder() -> WsSubscribeUserSettingsCommandBuilder {
        <WsSubscribeUserSettingsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeUserSettingsCommandBuilder {
    request_id: Option<String>,
    topic: Option<WsSubscribeUserSettingsCommandTopic>,
    r#type: Option<WsSubscribeUserSettingsCommandType>,
}

impl WsSubscribeUserSettingsCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeUserSettingsCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeUserSettingsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeUserSettingsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeUserSettingsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeUserSettingsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeUserSettingsCommand, BuildError> {
        Ok(WsSubscribeUserSettingsCommand {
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
