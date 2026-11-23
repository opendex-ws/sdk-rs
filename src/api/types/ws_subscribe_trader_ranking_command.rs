pub use crate::prelude::*;

/// WebSocket command that subscribes the connection to live trader-ranking updates. The parameters select the chain, time range, optional ranking filters, and pagination position.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribeTraderRankingCommand {
    /// Parameters for the trader-ranking subscription. Include `chain` and `timeRange`; optionally provide `endCursor`, USD PnL bounds, win-rate percentage bounds, buy/sell-count bounds, and latest-swap-age bounds in minutes. Omitted or `null` optional values do not apply that filter. `endCursor` selects the pagination position.
    pub params: TraderRankingLivecursorParams,
    /// Optional client-supplied string used to correlate this subscribe request. When provided, the server echoes it in the `subscribed` acknowledgement or any subscribe error; when omitted, the response omits `requestId`.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeTraderRankingCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeTraderRankingCommandType,
}

impl WsSubscribeTraderRankingCommand {
    pub fn builder() -> WsSubscribeTraderRankingCommandBuilder {
        <WsSubscribeTraderRankingCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTraderRankingCommandBuilder {
    params: Option<TraderRankingLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeTraderRankingCommandTopic>,
    r#type: Option<WsSubscribeTraderRankingCommandType>,
}

impl WsSubscribeTraderRankingCommandBuilder {
    pub fn params(mut self, value: TraderRankingLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeTraderRankingCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTraderRankingCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTraderRankingCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`params`](WsSubscribeTraderRankingCommandBuilder::params)
    /// - [`topic`](WsSubscribeTraderRankingCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTraderRankingCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTraderRankingCommand, BuildError> {
        Ok(WsSubscribeTraderRankingCommand {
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
