pub use crate::prelude::*;

/// WebSocket JSON command that starts a live `scanner:lookup` subscription. Set `type` to `subscribe`, `topic` to `scanner:lookup`, and provide search parameters in the required `params` object.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeScannerLookupCommand {
    /// Lookup search parameters for the subscription, optionally including `startCursor` and `endCursor` pagination cursors.
    pub params: ScannerLookupSubscriptionParams,
    /// Optional client-provided identifier for correlating the subscription request with the server response. When supplied, it is echoed in the `subscribed` acknowledgment or any resulting error.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Set this subscription topic to `scanner:lookup`.
    pub topic: WsSubscribeScannerLookupCommandTopic,
    /// Set this WebSocket command type to `subscribe`.
    pub r#type: WsSubscribeScannerLookupCommandType,
}

impl WsSubscribeScannerLookupCommand {
    pub fn builder() -> WsSubscribeScannerLookupCommandBuilder {
        <WsSubscribeScannerLookupCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeScannerLookupCommandBuilder {
    params: Option<ScannerLookupSubscriptionParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeScannerLookupCommandTopic>,
    r#type: Option<WsSubscribeScannerLookupCommandType>,
}

impl WsSubscribeScannerLookupCommandBuilder {
    pub fn params(mut self, value: ScannerLookupSubscriptionParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeScannerLookupCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeScannerLookupCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeScannerLookupCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`params`](WsSubscribeScannerLookupCommandBuilder::params)
    /// - [`topic`](WsSubscribeScannerLookupCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeScannerLookupCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeScannerLookupCommand, BuildError> {
        Ok(WsSubscribeScannerLookupCommand {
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
