pub use crate::prelude::*;

/// Authenticated WebSocket command for subscribing to the `bots:balance-changes` stream. Set `type` to `subscribe` and `topic` to `bots:balance-changes`. The optional `params` object may be omitted or set to `null`; both select the default live window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeBotsBalanceChangesCommand {
    /// Optional parameters for the global `bots:balance-changes` subscription. Send an object with optional `limit` (a positive integer, from 1 through 100 and defaulting to 20), `chain` (`SOL`), `sourceType` (`CALLER`, `TG`, `LIST`, or `WALLET`), and opaque `startCursor` and `endCursor` values; non-positive limits are rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<BotsBalanceChangesLivecursorParams>,
    /// Optional client-supplied correlation string, echoed unchanged in the `subscribed` acknowledgement or `error` response. No format or length constraint applies.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Subscription topic.
    pub topic: WsSubscribeBotsBalanceChangesCommandTopic,
    /// WebSocket command type.
    pub r#type: WsSubscribeBotsBalanceChangesCommandType,
}

impl WsSubscribeBotsBalanceChangesCommand {
    pub fn builder() -> WsSubscribeBotsBalanceChangesCommandBuilder {
        <WsSubscribeBotsBalanceChangesCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeBotsBalanceChangesCommandBuilder {
    params: Option<BotsBalanceChangesLivecursorParams>,
    request_id: Option<String>,
    topic: Option<WsSubscribeBotsBalanceChangesCommandTopic>,
    r#type: Option<WsSubscribeBotsBalanceChangesCommandType>,
}

impl WsSubscribeBotsBalanceChangesCommandBuilder {
    pub fn params(mut self, value: BotsBalanceChangesLivecursorParams) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: WsSubscribeBotsBalanceChangesCommandTopic) -> Self {
        self.topic = Some(value);
        self
    }

    pub fn r#type(mut self, value: WsSubscribeBotsBalanceChangesCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeBotsBalanceChangesCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeBotsBalanceChangesCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeBotsBalanceChangesCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeBotsBalanceChangesCommand, BuildError> {
        Ok(WsSubscribeBotsBalanceChangesCommand {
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
