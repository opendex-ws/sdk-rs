pub use crate::prelude::*;

/// Subscribe command for `scanner:stats`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeScannerStatsCommand {
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    pub topic: WsSubscribeScannerStatsCommandTopic,
    pub r#type: WsSubscribeScannerStatsCommandType,
}

impl WsSubscribeScannerStatsCommand {
    pub fn builder() -> WsSubscribeScannerStatsCommandBuilder {
        <WsSubscribeScannerStatsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeScannerStatsCommandBuilder {
    request_id: Option<String>,
    topic: Option<WsSubscribeScannerStatsCommandTopic>,
    r#type: Option<WsSubscribeScannerStatsCommandType>,
}

impl WsSubscribeScannerStatsCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeScannerStatsCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeScannerStatsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeScannerStatsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeScannerStatsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeScannerStatsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeScannerStatsCommand, BuildError> {
        Ok(WsSubscribeScannerStatsCommand {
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
