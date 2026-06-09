pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsClientMessageParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Value>,
    #[serde(default)]
    pub topic: String,
    pub r#type: WsClientMessageParamsType,
}

impl WsClientMessageParams {
    pub fn builder() -> WsClientMessageParamsBuilder {
        <WsClientMessageParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsClientMessageParamsBuilder {
    params: Option<serde_json::Value>,
    topic: Option<String>,
    r#type: Option<WsClientMessageParamsType>,
}

impl WsClientMessageParamsBuilder {
    pub fn params(mut self, value: serde_json::Value) -> Self {
        self.params = Some(value);
        self
    }

    pub fn topic(mut self, value: impl Into<String>) -> Self {
        self.topic = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsClientMessageParamsType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsClientMessageParams`].
    /// This method will fail if any of the following fields are not set:
    /// - [`topic`](WsClientMessageParamsBuilder::topic)
    /// - [`r#type`](WsClientMessageParamsBuilder::r#type)
    pub fn build(self) -> Result<WsClientMessageParams, BuildError> {
        Ok(WsClientMessageParams {
            params: self.params,
            topic: self
                .topic
                .ok_or_else(|| BuildError::missing_field("topic"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
