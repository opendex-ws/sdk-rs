pub use crate::prelude::*;

/// WebSocket command that starts a subscription to live price updates for the token identified by `token:{chain}:{address}:price`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTokenPriceCommand {
    /// Optional client-supplied identifier for correlating the subscription request. When provided, the server echoes it in the `subscribed` acknowledgement or any subscribe error; when omitted, responses omit `requestId`.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Token price topic identifying the chain and token address: `token:{chain}:{address}:price`. `{chain}` must be `SOL` or `RH`; the address must not contain `:`.
    pub topic: String,
    /// Subscription command operation.
    pub r#type: WsSubscribeTokenPriceCommandType,
}

impl WsSubscribeTokenPriceCommand {
    pub fn builder() -> WsSubscribeTokenPriceCommandBuilder {
        <WsSubscribeTokenPriceCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTokenPriceCommandBuilder {
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTokenPriceCommandType>,
}

impl WsSubscribeTokenPriceCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTokenPriceCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTokenPriceCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTokenPriceCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTokenPriceCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTokenPriceCommand, BuildError> {
        Ok(WsSubscribeTokenPriceCommand {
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
