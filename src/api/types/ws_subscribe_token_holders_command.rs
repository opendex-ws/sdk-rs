pub use crate::prelude::*;

/// WebSocket command for subscribing to holder events for a token. Set `type` to `subscribe` and `topic` to `token:{chain}:{address}:holders`; optionally provide `params` to select a cursor window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTokenHoldersCommand {
    /// Optional cursor window for the initial token-holder snapshot. Provide an `endCursor` to bound the snapshot, and optionally a `startCursor` to request a fixed range. A range that exceeds the supported window is rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<LivecursorWindowParams>,
    /// Optional client-supplied identifier for correlating this subscribe request with the server response. When provided, it is echoed in the subscribed acknowledgement or an error response; when omitted, no request identifier is included.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Token holder event topic in the form `token:{chain}:{address}:holders`, where `chain` is `SOL` or `RH`, and `address` is the token address without a colon.
    pub topic: String,
    /// Command operation.
    pub r#type: WsSubscribeTokenHoldersCommandType,
}

impl WsSubscribeTokenHoldersCommand {
    pub fn builder() -> WsSubscribeTokenHoldersCommandBuilder {
        <WsSubscribeTokenHoldersCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTokenHoldersCommandBuilder {
    params: Option<LivecursorWindowParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTokenHoldersCommandType>,
}

impl WsSubscribeTokenHoldersCommandBuilder {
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

    pub fn r#type(mut self, value: WsSubscribeTokenHoldersCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTokenHoldersCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTokenHoldersCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTokenHoldersCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTokenHoldersCommand, BuildError> {
        Ok(WsSubscribeTokenHoldersCommand {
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
