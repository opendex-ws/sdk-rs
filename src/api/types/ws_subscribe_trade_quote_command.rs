pub use crate::prelude::*;

/// Subscribe command for `quote:{chain}:{token}`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTradeQuoteCommand {
    pub params: TradeQuoteSubscriptionParams,
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Topic matching `quote:{chain}:{token}`.
    pub topic: String,
    pub r#type: WsSubscribeTradeQuoteCommandType,
}

impl WsSubscribeTradeQuoteCommand {
    pub fn builder() -> WsSubscribeTradeQuoteCommandBuilder {
        <WsSubscribeTradeQuoteCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTradeQuoteCommandBuilder {
    params: Option<TradeQuoteSubscriptionParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTradeQuoteCommandType>,
}

impl WsSubscribeTradeQuoteCommandBuilder {
    pub fn params(mut self, value: TradeQuoteSubscriptionParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTradeQuoteCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTradeQuoteCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`params`](WsSubscribeTradeQuoteCommandBuilder::params)
    /// - [`topic`](WsSubscribeTradeQuoteCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTradeQuoteCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTradeQuoteCommand, BuildError> {
        Ok(WsSubscribeTradeQuoteCommand {
            params: self
                .params
                .ok_or_else(|| BuildError::missing_field("params"))?,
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
