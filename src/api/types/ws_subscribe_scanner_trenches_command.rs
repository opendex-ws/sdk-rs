pub use crate::prelude::*;

/// WebSocket command to subscribe to `scanner:trenches` updates. Set `type` to `subscribe` and `topic` to `scanner:trenches`; omit `params` or send `null` to use the default `graduating` phase, or provide trenches subscription parameters.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribeScannerTrenchesCommand {
    /// Trenches subscription configuration. Omit it or set it to `null` to use the default `graduating` phase with no client-supplied filters or cursors; otherwise, send an object with `phase` (`new`, `graduating`, or `graduated`), optional flattened token-filter properties, and optional pagination cursors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<ScannerTrenchesSubscriptionParams>,
    /// Optional client-defined correlation identifier. The server echoes it in the subscription acknowledgement and any error response for this command. You may omit it when correlation is unnecessary; input also accepts `request_id` as an alias.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeScannerTrenchesCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeScannerTrenchesCommandType,
}

impl WsSubscribeScannerTrenchesCommand {
    pub fn builder() -> WsSubscribeScannerTrenchesCommandBuilder {
        <WsSubscribeScannerTrenchesCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeScannerTrenchesCommandBuilder {
    params: Option<ScannerTrenchesSubscriptionParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeScannerTrenchesCommandTopic>,
    r#type: Option<WsSubscribeScannerTrenchesCommandType>,
}

impl WsSubscribeScannerTrenchesCommandBuilder {
    pub fn params(mut self, value: ScannerTrenchesSubscriptionParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeScannerTrenchesCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeScannerTrenchesCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeScannerTrenchesCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeScannerTrenchesCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeScannerTrenchesCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeScannerTrenchesCommand, BuildError> {
        Ok(WsSubscribeScannerTrenchesCommand {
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
