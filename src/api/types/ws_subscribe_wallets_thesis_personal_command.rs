pub use crate::prelude::*;

/// Subscribe command for `wallets:thesis:personal`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribeWalletsThesisPersonalCommand {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<ThesisFilterParams>,
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    pub topic: WsSubscribeWalletsThesisPersonalCommandTopic,
    pub r#type: WsSubscribeWalletsThesisPersonalCommandType,
}

impl WsSubscribeWalletsThesisPersonalCommand {
    pub fn builder() -> WsSubscribeWalletsThesisPersonalCommandBuilder {
        <WsSubscribeWalletsThesisPersonalCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWalletsThesisPersonalCommandBuilder {
    params: Option<ThesisFilterParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWalletsThesisPersonalCommandTopic>,
    r#type: Option<WsSubscribeWalletsThesisPersonalCommandType>,
}

impl WsSubscribeWalletsThesisPersonalCommandBuilder {
    pub fn params(mut self, value: ThesisFilterParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWalletsThesisPersonalCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWalletsThesisPersonalCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWalletsThesisPersonalCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWalletsThesisPersonalCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWalletsThesisPersonalCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWalletsThesisPersonalCommand, BuildError> {
        Ok(WsSubscribeWalletsThesisPersonalCommand {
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
