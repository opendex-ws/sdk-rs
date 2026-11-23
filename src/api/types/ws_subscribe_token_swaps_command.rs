pub use crate::prelude::*;

/// WebSocket command for subscribing to live swap events for a token.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTokenSwapsCommand {
    /// Optional filters for swap events: `side` (`BUY` or `SELL`), inclusive decimal USD `minUsd` and `maxUsd` bounds, a non-empty `walletAddress`, and boolean `includeOutlier`. Filters are combined and validated; omit it or set it to `null` to subscribe without filters. Outlier swaps are excluded unless `includeOutlier` is `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<TokenSwapsFilterParams>,
    /// Optional client-supplied identifier echoed in the subscription acknowledgement or, when available, an error response for this request.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Token swap subscription topic in the form `token:{chain}:{address}:swaps`. `{chain}` must be `SOL` or `RH`; `{address}` is the token address.
    pub topic: String,
    /// Identifies this WebSocket command as a subscription request. Set to `subscribe`.
    pub r#type: WsSubscribeTokenSwapsCommandType,
}

impl WsSubscribeTokenSwapsCommand {
    pub fn builder() -> WsSubscribeTokenSwapsCommandBuilder {
        <WsSubscribeTokenSwapsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTokenSwapsCommandBuilder {
    params: Option<TokenSwapsFilterParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTokenSwapsCommandType>,
}

impl WsSubscribeTokenSwapsCommandBuilder {
    pub fn params(mut self, value: TokenSwapsFilterParams) -> Self {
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

    pub fn r#type(mut self, value: WsSubscribeTokenSwapsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTokenSwapsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTokenSwapsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTokenSwapsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTokenSwapsCommand, BuildError> {
        Ok(WsSubscribeTokenSwapsCommand {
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
