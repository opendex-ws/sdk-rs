pub use crate::prelude::*;

/// Subscribe command for `USER_PNL`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeUserPnlCommand {
    pub params: UserPnlParams,
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    pub topic: WsSubscribeUserPnlCommandTopic,
    pub r#type: WsSubscribeUserPnlCommandType,
}

impl WsSubscribeUserPnlCommand {
    pub fn builder() -> WsSubscribeUserPnlCommandBuilder {
        <WsSubscribeUserPnlCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeUserPnlCommandBuilder {
    params: Option<UserPnlParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeUserPnlCommandTopic>,
    r#type: Option<WsSubscribeUserPnlCommandType>,
}

impl WsSubscribeUserPnlCommandBuilder {
    pub fn params(mut self, value: UserPnlParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeUserPnlCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeUserPnlCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeUserPnlCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`params`](WsSubscribeUserPnlCommandBuilder::params)
    /// - [`topic`](WsSubscribeUserPnlCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeUserPnlCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeUserPnlCommand, BuildError> {
        Ok(WsSubscribeUserPnlCommand {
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
