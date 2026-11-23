pub use crate::prelude::*;

/// WebSocket command that subscribes the connection to live updates for a token terminal page identified by `topic`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribePageTerminalCommand {
    /// Optional terminal page request parameters. Provide an object matching `TerminalPageRequest`; omit it or set it to `null` to use the default parameters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<TerminalPageRequest>,
    /// Optional client-supplied string identifier. When provided, the server echoes it in the subscription acknowledgment or related error response.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Terminal subscription topic in the form `page:terminal:{chain}:{address}`. `{chain}` must be `SOL` or `RH`; `{address}` must be non-empty and contain no `:`.
    pub topic: String,
    /// Command type.
    pub r#type: WsSubscribePageTerminalCommandType,
}

impl WsSubscribePageTerminalCommand {
    pub fn builder() -> WsSubscribePageTerminalCommandBuilder {
        <WsSubscribePageTerminalCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribePageTerminalCommandBuilder {
    params: Option<TerminalPageRequest>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribePageTerminalCommandType>,
}

impl WsSubscribePageTerminalCommandBuilder {
    pub fn params(mut self, value: TerminalPageRequest) -> Self {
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

    pub fn r#type(mut self, value: WsSubscribePageTerminalCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribePageTerminalCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribePageTerminalCommandBuilder::topic)
    /// - [`r#type`](WsSubscribePageTerminalCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribePageTerminalCommand, BuildError> {
        Ok(WsSubscribePageTerminalCommand {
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
