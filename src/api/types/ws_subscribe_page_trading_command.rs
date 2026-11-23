pub use crate::prelude::*;

/// Authenticated WebSocket command that subscribes to live trading-page updates, including active and completed trades, trade presets, user settings, and wallets.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribePageTradingCommand {
    /// Optional trading-page source parameters. Omit it or set it to `null` to use the default empty `TradingPageRequest`; otherwise provide a `TradingPageRequest`, optionally including cursors under `sources.activeTrades` and `sources.completedTrades`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<TradingPageRequest>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. No format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribePageTradingCommandTopic,
    /// Command type.
    pub r#type: WsSubscribePageTradingCommandType,
}

impl WsSubscribePageTradingCommand {
    pub fn builder() -> WsSubscribePageTradingCommandBuilder {
        <WsSubscribePageTradingCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribePageTradingCommandBuilder {
    params: Option<TradingPageRequest>,
    request_id: Option<String>,
    topic: Option<WsSubscribePageTradingCommandTopic>,
    r#type: Option<WsSubscribePageTradingCommandType>,
}

impl WsSubscribePageTradingCommandBuilder {
    pub fn params(mut self, value: TradingPageRequest) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribePageTradingCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribePageTradingCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribePageTradingCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribePageTradingCommandBuilder::topic)
    /// - [`r#type`](WsSubscribePageTradingCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribePageTradingCommand, BuildError> {
        Ok(WsSubscribePageTradingCommand {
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
