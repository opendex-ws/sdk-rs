pub use crate::prelude::*;

/// WebSocket command to subscribe to `scanner:tokens` updates. Set `type` to `subscribe` and `topic` to `scanner:tokens`; optionally provide scanner filters and pagination in `params`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribeScannerTokensCommand {
    /// Optional scanner selection, filters, and pagination configuration. Omit it or set it to `null` to use trending rank, descending order, a 24-hour timeframe, and the first live page. Otherwise, send a `ScannerTokensSubscriptionParams` object with flattened filter groups; invalid fields, cursor combinations, or cursors that do not match the selected configuration cause a subscription error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<ScannerTokensSubscriptionParams>,
    /// Optional client-supplied correlation identifier. The server echoes it in the `subscribed` acknowledgement or an `error` response for this command. No uniqueness or format constraint is enforced.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeScannerTokensCommandTopic,
    /// Command type.
    pub r#type: WsSubscribeScannerTokensCommandType,
}

impl WsSubscribeScannerTokensCommand {
    pub fn builder() -> WsSubscribeScannerTokensCommandBuilder {
        <WsSubscribeScannerTokensCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeScannerTokensCommandBuilder {
    params: Option<ScannerTokensSubscriptionParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeScannerTokensCommandTopic>,
    r#type: Option<WsSubscribeScannerTokensCommandType>,
}

impl WsSubscribeScannerTokensCommandBuilder {
    pub fn params(mut self, value: ScannerTokensSubscriptionParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeScannerTokensCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeScannerTokensCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeScannerTokensCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeScannerTokensCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeScannerTokensCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeScannerTokensCommand, BuildError> {
        Ok(WsSubscribeScannerTokensCommand {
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
