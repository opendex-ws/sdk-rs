pub use crate::prelude::*;

/// Client-to-server command that subscribes a WebSocket connection to trader overview updates for a specific chain and wallet. The subscription uses `params.timeRange` and delivers `TRADER_OVERVIEW` events.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTraderOverviewCommand {
    /// Parameters for the live trader-overview query, including the required `timeRange` that selects the reporting period.
    pub params: TraderOverviewLivecursorParams,
    /// Optional client-supplied identifier echoed in the `subscribed` acknowledgement or an error response for this subscription request. If omitted, responses omit `requestId`.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Trader overview topic identifying the chain and wallet to monitor, in the form `traders:{chain}:{wallet}:overview`. `{chain}` must be `SOL` or `RH`, and `{wallet}` is the wallet-address segment and must not contain `:`.
    pub topic: String,
    /// Command type.
    pub r#type: WsSubscribeTraderOverviewCommandType,
}

impl WsSubscribeTraderOverviewCommand {
    pub fn builder() -> WsSubscribeTraderOverviewCommandBuilder {
        <WsSubscribeTraderOverviewCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTraderOverviewCommandBuilder {
    params: Option<TraderOverviewLivecursorParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTraderOverviewCommandType>,
}

impl WsSubscribeTraderOverviewCommandBuilder {
    pub fn params(mut self, value: TraderOverviewLivecursorParams) -> Self {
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

    pub fn r#type(mut self, value: WsSubscribeTraderOverviewCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTraderOverviewCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`params`](WsSubscribeTraderOverviewCommandBuilder::params)
    /// - [`topic`](WsSubscribeTraderOverviewCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTraderOverviewCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTraderOverviewCommand, BuildError> {
        Ok(WsSubscribeTraderOverviewCommand {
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
