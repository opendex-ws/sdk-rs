pub use crate::prelude::*;

/// WebSocket command for subscribing to top-trader updates for a token topic.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTokenTopTradersCommand {
    /// Optional client-supplied string echoed in the subscription acknowledgement or subscription error response to correlate it with this request. If omitted, the response omits `requestId`.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Topic for top-trader updates in the form `token:{chain}:{address}:top_traders`, using `SOL` and `RH` as the chain. The address may identify a token or pair; pair addresses are resolved to the canonical token address. Do not add topic segments or send `params`, including cursor or window parameters.
    pub topic: String,
    /// Subscription command type.
    pub r#type: WsSubscribeTokenTopTradersCommandType,
}

impl WsSubscribeTokenTopTradersCommand {
    pub fn builder() -> WsSubscribeTokenTopTradersCommandBuilder {
        <WsSubscribeTokenTopTradersCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTokenTopTradersCommandBuilder {
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTokenTopTradersCommandType>,
}

impl WsSubscribeTokenTopTradersCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTokenTopTradersCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTokenTopTradersCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTokenTopTradersCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTokenTopTradersCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTokenTopTradersCommand, BuildError> {
        Ok(WsSubscribeTokenTopTradersCommand {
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
