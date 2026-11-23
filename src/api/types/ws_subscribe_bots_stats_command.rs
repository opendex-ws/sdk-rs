pub use crate::prelude::*;

/// Authenticated WebSocket command that subscribes to the fixed `bots:stats` topic. A successful subscription delivers matching bot-statistics updates as `BOTS_STATS` messages.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeBotsStatsCommand {
    /// Optional filters for the authenticated `bots:stats` subscription. Omit `params` or send `null` for unfiltered statistics; otherwise provide optional `sourceType` and `chain` values defined by `BotsStatsPageSource`. Cursor parameters are not accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<BotsStatsPageSource>,
    /// Optional client-supplied identifier echoed unchanged in the `subscribed` acknowledgement or any immediate subscription error. It does not affect the subscription topic or parameters.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeBotsStatsCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeBotsStatsCommandType,
}

impl WsSubscribeBotsStatsCommand {
    pub fn builder() -> WsSubscribeBotsStatsCommandBuilder {
        <WsSubscribeBotsStatsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeBotsStatsCommandBuilder {
    params: Option<BotsStatsPageSource>,
    request_id: Option<String>,
    topic: Option<WsSubscribeBotsStatsCommandTopic>,
    r#type: Option<WsSubscribeBotsStatsCommandType>,
}

impl WsSubscribeBotsStatsCommandBuilder {
    pub fn params(mut self, value: BotsStatsPageSource) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeBotsStatsCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeBotsStatsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeBotsStatsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeBotsStatsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeBotsStatsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeBotsStatsCommand, BuildError> {
        Ok(WsSubscribeBotsStatsCommand {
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
