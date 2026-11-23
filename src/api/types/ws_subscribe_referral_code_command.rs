pub use crate::prelude::*;

/// WebSocket command that subscribes an authenticated connection to live referral-code updates for the authenticated user. Authenticate the connection before sending it; unauthenticated requests fail. Send `type` as `subscribe` and `topic` as `referral:code`; `requestId` is optional and is echoed in the subscription acknowledgement or an error response.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeReferralCodeCommand {
    /// Optional client-supplied identifier echoed in the subscription acknowledgement or error response. If omitted, those responses omit `requestId`.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeReferralCodeCommandTopic,
    /// Command type.
    pub r#type: WsSubscribeReferralCodeCommandType,
}

impl WsSubscribeReferralCodeCommand {
    pub fn builder() -> WsSubscribeReferralCodeCommandBuilder {
        <WsSubscribeReferralCodeCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeReferralCodeCommandBuilder {
    request_id: Option<String>,
    topic: Option<WsSubscribeReferralCodeCommandTopic>,
    r#type: Option<WsSubscribeReferralCodeCommandType>,
}

impl WsSubscribeReferralCodeCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeReferralCodeCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeReferralCodeCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeReferralCodeCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeReferralCodeCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeReferralCodeCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeReferralCodeCommand, BuildError> {
        Ok(WsSubscribeReferralCodeCommand {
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
