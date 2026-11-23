pub use crate::prelude::*;

/// WebSocket command that subscribes to live PnL detail updates for one trader and token.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTraderTokenPnlDetailCommand {
    /// Parameters for the token-level PnL detail subscription. Include `timeRange` to select the reporting period.
    pub params: TraderTokenPnlDetailLivecursorParams,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. The legacy `request_id` spelling is also accepted; no format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Topic for the trader-token PnL detail stream, formatted as `traders:{chain}:{wallet}:tokens:{token}:pnl`. Use `SOL` and `RH` for `{chain}`, and provide the trader wallet and token addresses for `{wallet}` and `{token}`.
    pub topic: String,
    /// Subscription command type. Set to `subscribe`.
    pub r#type: WsSubscribeTraderTokenPnlDetailCommandType,
}

impl WsSubscribeTraderTokenPnlDetailCommand {
    pub fn builder() -> WsSubscribeTraderTokenPnlDetailCommandBuilder {
        <WsSubscribeTraderTokenPnlDetailCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTraderTokenPnlDetailCommandBuilder {
    params: Option<TraderTokenPnlDetailLivecursorParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTraderTokenPnlDetailCommandType>,
}

impl WsSubscribeTraderTokenPnlDetailCommandBuilder {
    pub fn params(mut self, value: TraderTokenPnlDetailLivecursorParams) -> Self {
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

    pub fn r#type(mut self, value: WsSubscribeTraderTokenPnlDetailCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTraderTokenPnlDetailCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`params`](WsSubscribeTraderTokenPnlDetailCommandBuilder::params)
    /// - [`topic`](WsSubscribeTraderTokenPnlDetailCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTraderTokenPnlDetailCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTraderTokenPnlDetailCommand, BuildError> {
        Ok(WsSubscribeTraderTokenPnlDetailCommand {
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
