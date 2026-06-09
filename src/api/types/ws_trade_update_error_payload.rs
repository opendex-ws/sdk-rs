pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WsTradeUpdateErrorPayload {
    #[serde(default)]
    pub error: String,
}

impl WsTradeUpdateErrorPayload {
    pub fn builder() -> WsTradeUpdateErrorPayloadBuilder {
        <WsTradeUpdateErrorPayloadBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTradeUpdateErrorPayloadBuilder {
    error: Option<String>,
}

impl WsTradeUpdateErrorPayloadBuilder {
    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WsTradeUpdateErrorPayload`].
    /// This method will fail if any of the following fields are not set:
    /// - [`error`](WsTradeUpdateErrorPayloadBuilder::error)
    pub fn build(self) -> Result<WsTradeUpdateErrorPayload, BuildError> {
        Ok(WsTradeUpdateErrorPayload {
            error: self
                .error
                .ok_or_else(|| BuildError::missing_field("error"))?,
        })
    }
}
