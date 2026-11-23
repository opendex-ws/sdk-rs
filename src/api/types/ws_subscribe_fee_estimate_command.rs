pub use crate::prelude::*;

/// Subscribe command for `fee-estimate:{chain}`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeFeeEstimateCommand {
    /// Optional identifier echoed back in the acknowledgement so a client can match it to this command.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Topic matching `fee-estimate:{chain}`.
    pub topic: String,
    /// WebSocket command type.
    pub r#type: WsSubscribeFeeEstimateCommandType,
}

impl WsSubscribeFeeEstimateCommand {
    pub fn builder() -> WsSubscribeFeeEstimateCommandBuilder {
        <WsSubscribeFeeEstimateCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeFeeEstimateCommandBuilder {
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeFeeEstimateCommandType>,
}

impl WsSubscribeFeeEstimateCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeFeeEstimateCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeFeeEstimateCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeFeeEstimateCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeFeeEstimateCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeFeeEstimateCommand, BuildError> {
        Ok(WsSubscribeFeeEstimateCommand {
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
