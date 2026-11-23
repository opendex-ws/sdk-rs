pub use crate::prelude::*;

/// WebSocket command that subscribes to migration events for a token or resolvable pair address.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsSubscribeTokenMigrationCommand {
    /// Optional client-supplied string echoed in the `subscribed` acknowledgement or subscription error to correlate the response with the request. The server also accepts the legacy `request_id` input name.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Migration-event topic in the form `token:{chain}:{address}:migration`. `{chain}` must be `SOL` or `RH`; `{address}` must be a token or resolvable pair address without colons. Resolvable addresses are canonicalized before subscription.
    pub topic: String,
    /// Subscription command operation.
    pub r#type: WsSubscribeTokenMigrationCommandType,
}

impl WsSubscribeTokenMigrationCommand {
    pub fn builder() -> WsSubscribeTokenMigrationCommandBuilder {
        <WsSubscribeTokenMigrationCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsSubscribeTokenMigrationCommandBuilder {
    request_id: Option<String>,
    topic: Option<String>,
    r#type: Option<WsSubscribeTokenMigrationCommandType>,
}

impl WsSubscribeTokenMigrationCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsSubscribeTokenMigrationCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsSubscribeTokenMigrationCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsSubscribeTokenMigrationCommandBuilder::topic)
    /// - [`r#type`](WsSubscribeTokenMigrationCommandBuilder::r#type)
    pub fn build(self) -> Result<WsSubscribeTokenMigrationCommand, BuildError> {
        Ok(WsSubscribeTokenMigrationCommand {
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
