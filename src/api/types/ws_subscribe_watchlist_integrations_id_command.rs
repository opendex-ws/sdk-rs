pub use crate::prelude::*;

/// Subscribe command for `watchlist:integrations:{integrationId}`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribeWatchlistIntegrationsIdCommand {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<CustomSignalFeedLivecursorParams>,
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Topic matching `watchlist:integrations:{integrationId}`.
    pub topic: String,
    pub r#type: WsSubscribeWatchlistIntegrationsIdCommandType,
}

impl WsSubscribeWatchlistIntegrationsIdCommand {
    pub fn builder() -> WsSubscribeWatchlistIntegrationsIdCommandBuilder {
        <WsSubscribeWatchlistIntegrationsIdCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistIntegrationsIdCommandBuilder {
    params: Option<CustomSignalFeedLivecursorParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeWatchlistIntegrationsIdCommandType>,
}

impl WsSubscribeWatchlistIntegrationsIdCommandBuilder {
    pub fn params(mut self, value: CustomSignalFeedLivecursorParams) -> Self {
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

    pub fn r#type(mut self, value: WsSubscribeWatchlistIntegrationsIdCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistIntegrationsIdCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistIntegrationsIdCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistIntegrationsIdCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistIntegrationsIdCommand, BuildError> {
        Ok(WsSubscribeWatchlistIntegrationsIdCommand {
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
