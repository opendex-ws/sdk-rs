pub use crate::prelude::*;

/// WebSocket command for subscribing to a token candle stream in price mode.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTokenCandleDefaultCommand {
    /// Optional client-supplied string echoed in the `subscribed` acknowledgment or an error response for correlation. If omitted or `null`, those responses omit `requestId`; no additional format is required.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Token candle subscription topic in the form `token:{chain}:{address}:candle:{timeframe}`. `{chain}` must be `SOL` or `RH`; `{address}` must not contain a colon; and `{timeframe}` must be `1s`, `5s`, `15s`, `30s`, `1m`, `5m`, `15m`, `30m`, `1h`, `4h`, `6h`, `12h`, or `24h`. The unsuffixed form subscribes to price candles.
    pub topic: String,
    /// Command operation.
    pub r#type: WsSubscribeTokenCandleDefaultCommandType,
}

impl WsSubscribeTokenCandleDefaultCommand {
    pub fn builder() -> WsSubscribeTokenCandleDefaultCommandBuilder {
        <WsSubscribeTokenCandleDefaultCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTokenCandleDefaultCommandBuilder {
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTokenCandleDefaultCommandType>,
}

impl WsSubscribeTokenCandleDefaultCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTokenCandleDefaultCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTokenCandleDefaultCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTokenCandleDefaultCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTokenCandleDefaultCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTokenCandleDefaultCommand, BuildError> {
        Ok(WsSubscribeTokenCandleDefaultCommand {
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
