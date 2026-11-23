pub use crate::prelude::*;

/// WebSocket command for subscribing an authenticated connection to live wallet-page updates. Set `type` to `subscribe` and `topic` to `page:wallet`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsSubscribePageWalletCommand {
    /// Optional wallet-page request parameters. Omit it or set it to `null` for the default request. When supplied, the object may contain only `sources`; `sources.wallets` may be omitted, `{}`, or `null` and does not disable the wallet source. Unknown fields are rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<WalletPageRequest>,
    /// Optional client-supplied correlation identifier. When provided, the server echoes it in the subscription acknowledgement or error response.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribePageWalletCommandTopic,
    /// Command type.
    pub r#type: WsSubscribePageWalletCommandType,
}

impl WsSubscribePageWalletCommand {
    pub fn builder() -> WsSubscribePageWalletCommandBuilder {
        <WsSubscribePageWalletCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribePageWalletCommandBuilder {
    params: Option<WalletPageRequest>,
    request_id: Option<String>,
    topic: Option<WsSubscribePageWalletCommandTopic>,
    r#type: Option<WsSubscribePageWalletCommandType>,
}

impl WsSubscribePageWalletCommandBuilder {
    pub fn params(mut self, value: WalletPageRequest) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribePageWalletCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribePageWalletCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribePageWalletCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribePageWalletCommandBuilder::topic)
    /// - [`r#type`](WsSubscribePageWalletCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribePageWalletCommand, BuildError> {
        Ok(WsSubscribePageWalletCommand {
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
