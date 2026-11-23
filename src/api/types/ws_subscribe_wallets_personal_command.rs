pub use crate::prelude::*;

/// Subscribe command for `wallets:personal`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeWalletsPersonalCommand {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<LabeledWalletFilterParams>,
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    pub topic: WsSubscribeWalletsPersonalCommandTopic,
    pub r#type: WsSubscribeWalletsPersonalCommandType,
}

impl WsSubscribeWalletsPersonalCommand {
    pub fn builder() -> WsSubscribeWalletsPersonalCommandBuilder {
        <WsSubscribeWalletsPersonalCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeWalletsPersonalCommandBuilder {
    params: Option<LabeledWalletFilterParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeWalletsPersonalCommandTopic>,
    r#type: Option<WsSubscribeWalletsPersonalCommandType>,
}

impl WsSubscribeWalletsPersonalCommandBuilder {
    pub fn params(mut self, value: LabeledWalletFilterParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeWalletsPersonalCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeWalletsPersonalCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeWalletsPersonalCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeWalletsPersonalCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeWalletsPersonalCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeWalletsPersonalCommand, BuildError> {
        Ok(WsSubscribeWalletsPersonalCommand {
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
