pub use crate::prelude::*;

/// WebSocket command to subscribe to public live `peg-prices` updates. Set `type` to `subscribe` and `topic` to `peg-prices`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribePegPricesCommand {
    /// Optional client-supplied correlation value. When provided, the server echoes it in the `subscribed` acknowledgement or an error for this subscription request; it is not the subscription identifier.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// WebSocket subscription topic for peg-price updates. Set this value exactly to `peg-prices`; the same literal identifies the broadcast topic.
    pub topic: WsSubscribePegPricesCommandTopic,
    /// WebSocket command type for subscribing to the `peg-prices` topic. Set this value to `subscribe`.
    pub r#type: WsSubscribePegPricesCommandType,
}

impl WsSubscribePegPricesCommand {
    pub fn builder() -> WsSubscribePegPricesCommandBuilder {
        <WsSubscribePegPricesCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribePegPricesCommandBuilder {
    request_id: Option<String>,
    topic: Option<WsSubscribePegPricesCommandTopic>,
    r#type: Option<WsSubscribePegPricesCommandType>,
}

impl WsSubscribePegPricesCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribePegPricesCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribePegPricesCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribePegPricesCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribePegPricesCommandBuilder::topic)
    /// - [`r#type`](WsSubscribePegPricesCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribePegPricesCommand, BuildError> {
        Ok(WsSubscribePegPricesCommand {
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
