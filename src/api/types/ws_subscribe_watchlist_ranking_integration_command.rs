pub use crate::prelude::*;

/// Subscribe command for `watchlist:ranking:integrations:{integrationId}`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribeWatchlistRankingIntegrationCommand {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WatchlistRankingLivecursorParams>,
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Topic matching `watchlist:ranking:integrations:{integrationId}`.
    pub topic: String,
    pub r#type: WsSubscribeWatchlistRankingIntegrationCommandType,
}

impl WsSubscribeWatchlistRankingIntegrationCommand {
    pub fn builder() -> WsSubscribeWatchlistRankingIntegrationCommandBuilder {
        <WsSubscribeWatchlistRankingIntegrationCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistRankingIntegrationCommandBuilder {
    params: Option<WatchlistRankingLivecursorParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeWatchlistRankingIntegrationCommandType>,
}

impl WsSubscribeWatchlistRankingIntegrationCommandBuilder {
    pub fn params(mut self, value: WatchlistRankingLivecursorParams) -> Self {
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

    pub fn r#type(mut self, value: WsSubscribeWatchlistRankingIntegrationCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistRankingIntegrationCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistRankingIntegrationCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistRankingIntegrationCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistRankingIntegrationCommand, BuildError> {
        Ok(WsSubscribeWatchlistRankingIntegrationCommand {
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
