pub use crate::prelude::*;

/// WebSocket command that stops an existing subscription identified by `subId`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsUnsubscribeCommand {
    /// Optional client-defined identifier echoed in the `unsubscribed` or `error` response for this command. Omit it when response correlation is not needed; when omitted, the response also omits `requestId`.
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Identifier of the existing WebSocket subscription to stop.
    #[serde(rename = "subId")]
    pub sub_id: String,
    /// Command type.
    pub r#type: WsUnsubscribeCommandType,
}

impl WsUnsubscribeCommand {
    pub fn builder() -> WsUnsubscribeCommandBuilder {
        <WsUnsubscribeCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUnsubscribeCommandBuilder {
    request_id: Option<String>,
    sub_id: Option<String>,
    r#type: Option<WsUnsubscribeCommandType>,
}

impl WsUnsubscribeCommandBuilder {
    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn sub_id(mut self, value: impl Into<String>) -> Self {
        self.sub_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsUnsubscribeCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsUnsubscribeCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sub_id`](WsUnsubscribeCommandBuilder::sub_id)
    /// - [`r#type`](WsUnsubscribeCommandBuilder::r#type)
    pub fn build(self) -> Result<WsUnsubscribeCommand, BuildError> {
        Ok(WsUnsubscribeCommand {
            request_id: self.request_id,
            sub_id: self
                .sub_id
                .ok_or_else(|| BuildError::missing_field("sub_id"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
