pub use crate::prelude::*;

/// WebSocket command that subscribes to a token's developer-token state. Set `type` to `subscribe` and `topic` to `token:{chain}:{address}:dev_tokens`; `params` may optionally define a livecursor window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTokenDevTokensCommand {
    /// Optional cursor bounds for the development-token subscription. Provide `endCursor` to start at a cursor, or provide both `startCursor` and `endCursor` for a fixed window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<LivecursorWindowParams>,
    /// Optional opaque client identifier. When provided, it is echoed in the subscription acknowledgement and in errors for this command. If omitted, responses omit this field. No format or uniqueness is required.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Token developer-token topic in the form `token:{chain}:{address}:dev_tokens`, where `{chain}` is `SOL` or `RH`, and `{address}` contains no colon.
    pub topic: String,
    /// Subscription command operation.
    pub r#type: WsSubscribeTokenDevTokensCommandType,
}

impl WsSubscribeTokenDevTokensCommand {
    pub fn builder() -> WsSubscribeTokenDevTokensCommandBuilder {
        <WsSubscribeTokenDevTokensCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTokenDevTokensCommandBuilder {
    params: Option<LivecursorWindowParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTokenDevTokensCommandType>,
}

impl WsSubscribeTokenDevTokensCommandBuilder {
    pub fn params(mut self, value: LivecursorWindowParams) -> Self {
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

    pub fn r#type(mut self, value: WsSubscribeTokenDevTokensCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTokenDevTokensCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTokenDevTokensCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTokenDevTokensCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTokenDevTokensCommand, BuildError> {
        Ok(WsSubscribeTokenDevTokensCommand {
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
