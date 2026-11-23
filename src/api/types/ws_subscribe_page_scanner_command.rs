pub use crate::prelude::*;

/// WebSocket command that subscribes the connection to live scanner-page updates. Set `type` to `subscribe` and `topic` to `page:scanner`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribePageScannerCommand {
    /// Optional parameters for the scanner-page subscription. Omit it or set it to `null` to use an empty `ScannerPageRequest`, which subscribes to the default `new`, `trending`, `topVolume`, and `topGainers` views. Otherwise, provide an object with `sources` entries matching `ScannerPageRequest`; invalid or unknown fields cause the subscription to fail.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<ScannerPageRequest>,
    /// Optional client-defined string used to correlate this subscribe command with the server response. When supplied, it is echoed in the `subscribed` acknowledgement or subscribe error.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribePageScannerCommandTopic,
    /// Command type.
    pub r#type: WsSubscribePageScannerCommandType,
}

impl WsSubscribePageScannerCommand {
    pub fn builder() -> WsSubscribePageScannerCommandBuilder {
        <WsSubscribePageScannerCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribePageScannerCommandBuilder {
    params: Option<ScannerPageRequest>,
    request_id: Option<String>,
    topic: Option<WsSubscribePageScannerCommandTopic>,
    r#type: Option<WsSubscribePageScannerCommandType>,
}

impl WsSubscribePageScannerCommandBuilder {
    pub fn params(mut self, value: ScannerPageRequest) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribePageScannerCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribePageScannerCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribePageScannerCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribePageScannerCommandBuilder::topic)
    /// - [`r#type`](WsSubscribePageScannerCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribePageScannerCommand, BuildError> {
        Ok(WsSubscribePageScannerCommand {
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
