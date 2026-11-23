pub use crate::prelude::*;

/// WebSocket command for subscribing to a token candle stream. Send `type: "subscribe"` with a mode-specific candle topic; matching updates are delivered as `TOKEN_CANDLE` messages.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTokenCandleCommand {
    /// Optional client-provided value echoed in the server's `subscribed` acknowledgement or any resulting subscription error to correlate the response with this command. Responses omit `requestId` when it is not provided.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Mode-specific token candle topic in the format `token:{chain}:{address}:candle:{timeframe}:{mode}`. `{chain}` must be `SOL` or `RH`; `{address}` is a token or pair address without `:`; `{timeframe}` must be `1s`, `5s`, `15s`, `30s`, `1m`, `5m`, `15m`, `30m`, `1h`, `4h`, `6h`, `12h`, or `24h`; and `{mode}` must be `price` or `marketCap`. Example: `token:SOL:So11111111111111111111111111111111111111112:candle:5m:marketCap`.
    pub topic: String,
    /// Command type.
    pub r#type: WsSubscribeTokenCandleCommandType,
}

impl WsSubscribeTokenCandleCommand {
    pub fn builder() -> WsSubscribeTokenCandleCommandBuilder {
        <WsSubscribeTokenCandleCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTokenCandleCommandBuilder {
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTokenCandleCommandType>,
}

impl WsSubscribeTokenCandleCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTokenCandleCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTokenCandleCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTokenCandleCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTokenCandleCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTokenCandleCommand, BuildError> {
        Ok(WsSubscribeTokenCandleCommand {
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
