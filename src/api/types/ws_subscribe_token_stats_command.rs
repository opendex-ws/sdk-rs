pub use crate::prelude::*;

/// WebSocket command that subscribes to live `TOKEN_STATS` snapshots for `token:{chain}:{address}:stats`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTokenStatsCommand {
    /// Optional client-provided correlation identifier. When provided, it is echoed in the subscription acknowledgement or an error response; `request_id` is also accepted as a legacy name.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Token statistics subscription topic in the form `token:{chain}:{address}:stats`, using `SOL` and `RH` as the chain. The address must not contain `:` and may identify a token or pair; pair addresses are accepted as aliases and acknowledged using the canonical token topic. The topic resolves to `TOKEN_STATS` events.
    pub topic: String,
    /// Command operation.
    pub r#type: WsSubscribeTokenStatsCommandType,
}

impl WsSubscribeTokenStatsCommand {
    pub fn builder() -> WsSubscribeTokenStatsCommandBuilder {
        <WsSubscribeTokenStatsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTokenStatsCommandBuilder {
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTokenStatsCommandType>,
}

impl WsSubscribeTokenStatsCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTokenStatsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTokenStatsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTokenStatsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTokenStatsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTokenStatsCommand, BuildError> {
        Ok(WsSubscribeTokenStatsCommand {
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
