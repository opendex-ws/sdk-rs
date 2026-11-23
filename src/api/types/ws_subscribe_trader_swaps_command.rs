pub use crate::prelude::*;

/// WebSocket command for subscribing to a trader wallet’s swap-history stream on SOL and RH.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTraderSwapsCommand {
    /// Optional parameters for the trader swaps live query. Set `endCursor` to subscribe from a specific pagination position; omit `params`, set it to `null`, or omit `endCursor` to start without a cursor. Unknown properties are rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<TraderSwapsLivecursorParams>,
    /// Optional client-provided string used to correlate this subscription request with the server’s `subscribed` acknowledgement or an error response.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Topic identifying a trader wallet’s swap-history stream. Use `traders:{chain}:{wallet}:swaps`, with `SOL` and `RH` as `{chain}` and a valid trader address as `{wallet}`.
    pub topic: String,
    /// Set to `subscribe` to request a WebSocket subscription.
    pub r#type: WsSubscribeTraderSwapsCommandType,
}

impl WsSubscribeTraderSwapsCommand {
    pub fn builder() -> WsSubscribeTraderSwapsCommandBuilder {
        <WsSubscribeTraderSwapsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTraderSwapsCommandBuilder {
    params: Option<TraderSwapsLivecursorParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTraderSwapsCommandType>,
}

impl WsSubscribeTraderSwapsCommandBuilder {
    pub fn params(mut self, value: TraderSwapsLivecursorParams) -> Self {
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

    pub fn r#type(mut self, value: WsSubscribeTraderSwapsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTraderSwapsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTraderSwapsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTraderSwapsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTraderSwapsCommand, BuildError> {
        Ok(WsSubscribeTraderSwapsCommand {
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
