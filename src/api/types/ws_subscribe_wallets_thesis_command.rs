pub use crate::prelude::*;

/// Subscribe command for `wallets:thesis`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribeWalletsThesisCommand {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<ThesisFilterParams>,
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    pub topic: WsSubscribeWalletsThesisCommandTopic,
    pub r#type: WsSubscribeWalletsThesisCommandType,
}

impl WsSubscribeWalletsThesisCommand {
    pub fn builder() -> WsSubscribeWalletsThesisCommandBuilder {
        <WsSubscribeWalletsThesisCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWalletsThesisCommandBuilder {
    params: Option<ThesisFilterParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWalletsThesisCommandTopic>,
    r#type: Option<WsSubscribeWalletsThesisCommandType>,
}

impl WsSubscribeWalletsThesisCommandBuilder {
    pub fn params(mut self, value: ThesisFilterParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWalletsThesisCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWalletsThesisCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWalletsThesisCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWalletsThesisCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWalletsThesisCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWalletsThesisCommand, BuildError> {
        Ok(WsSubscribeWalletsThesisCommand {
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
