pub use crate::prelude::*;

/// WebSocket command that subscribes to swap updates for a trader wallet and token on a selected chain.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTraderTokenSwapsCommand {
    /// Optional cursor parameters for the subscription. The object accepts only `endCursor`, an opaque cursor from a prior pagination response. Omit it or set it to `null` to start from the beginning; an invalid cursor causes the initial subscription load to fail.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<TraderSwapsLivecursorParams>,
    /// Optional client-supplied string used to correlate the subscribe command. When provided, the server echoes it in the `subscribed` acknowledgement or an error response for the command.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Topic identifying swap updates for one wallet and token: `traders:{chain}:{wallet}:tokens:{token}:swaps`. Use `SOL` and `RH` for `{chain}`, and replace the other placeholders with the wallet and token addresses.
    pub topic: String,
    /// Command type.
    pub r#type: WsSubscribeTraderTokenSwapsCommandType,
}

impl WsSubscribeTraderTokenSwapsCommand {
    pub fn builder() -> WsSubscribeTraderTokenSwapsCommandBuilder {
        <WsSubscribeTraderTokenSwapsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTraderTokenSwapsCommandBuilder {
    params: Option<TraderSwapsLivecursorParams>,
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTraderTokenSwapsCommandType>,
}

impl WsSubscribeTraderTokenSwapsCommandBuilder {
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

    pub fn r#type(mut self, value: WsSubscribeTraderTokenSwapsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTraderTokenSwapsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTraderTokenSwapsCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTraderTokenSwapsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTraderTokenSwapsCommand, BuildError> {
        Ok(WsSubscribeTraderTokenSwapsCommand {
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
