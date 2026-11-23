pub use crate::prelude::*;

/// WebSocket command for subscribing to live token-position PnL updates for a trader wallet.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTraderTokenPnlCommand {
    /// Required parameters for the token PnL subscription. Set `timeRange` to `ONE_HOUR`, `ONE_DAY`, or `NINETY_DAY`; optionally set `status` to `ACTIVE` or `PAUSED` to filter positions, and pass `endCursor` to select a subsequent page. Omit, set to `null`, or leave `endCursor` empty to request the first page; reuse a returned `pagination.nextCursor` unchanged to request the next page.
    pub params: TraderTokenPnlLivecursorParams,
    /// Optional client-supplied identifier echoed in the `subscribed` acknowledgement or an error response for this subscription request. It does not change subscription behavior.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Trader token-position PnL topic in the form `traders:{chain}:{wallet}:tokens`. `chain` must be `SOL` or `RH`, and `wallet` must be a wallet identifier without a colon.
    pub topic: String,
    /// Command type.
    pub r#type: WsSubscribeTraderTokenPnlCommandType,
}

impl WsSubscribeTraderTokenPnlCommand {
    pub fn builder() -> WsSubscribeTraderTokenPnlCommandBuilder {
        <WsSubscribeTraderTokenPnlCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTraderTokenPnlCommandBuilder {
    params: Option<TraderTokenPnlLivecursorParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTraderTokenPnlCommandType>,
}

impl WsSubscribeTraderTokenPnlCommandBuilder {
    pub fn params(mut self, value: TraderTokenPnlLivecursorParams) -> Self {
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

    pub fn r#type(mut self, value: WsSubscribeTraderTokenPnlCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTraderTokenPnlCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`params`](WsSubscribeTraderTokenPnlCommandBuilder::params)
    /// - [`topic`](WsSubscribeTraderTokenPnlCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTraderTokenPnlCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTraderTokenPnlCommand, BuildError> {
        Ok(WsSubscribeTraderTokenPnlCommand {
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
