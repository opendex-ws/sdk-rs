pub use crate::prelude::*;

/// Subscribe command for `watchlist:integrations`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWatchlistIntegrationsCommand {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<AllCustomSignalsFeedLivecursorParams>,
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    pub topic: WsSubscribeWatchlistIntegrationsCommandTopic,
    pub r#type: WsSubscribeWatchlistIntegrationsCommandType,
}

impl WsSubscribeWatchlistIntegrationsCommand {
    pub fn builder() -> WsSubscribeWatchlistIntegrationsCommandBuilder {
        <WsSubscribeWatchlistIntegrationsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWatchlistIntegrationsCommandBuilder {
    params: Option<AllCustomSignalsFeedLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWatchlistIntegrationsCommandTopic>,
    r#type: Option<WsSubscribeWatchlistIntegrationsCommandType>,
}

impl WsSubscribeWatchlistIntegrationsCommandBuilder {
    pub fn params(mut self, value: AllCustomSignalsFeedLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWatchlistIntegrationsCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWatchlistIntegrationsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWatchlistIntegrationsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWatchlistIntegrationsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWatchlistIntegrationsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWatchlistIntegrationsCommand, BuildError> {
        Ok(WsSubscribeWatchlistIntegrationsCommand {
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
