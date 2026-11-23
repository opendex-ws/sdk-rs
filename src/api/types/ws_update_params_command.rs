pub use crate::prelude::*;

/// Replace a single-window subscription's params in place (a quote stream's amount). The subscription keeps its `subId`; frames after `params_updated` carry the new window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsUpdateParamsCommand {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(rename = "subId")]
    pub sub_id: String,
    pub r#type: WsUpdateParamsCommandType,
}

impl WsUpdateParamsCommand {
    pub fn builder() -> WsUpdateParamsCommandBuilder {
        <WsUpdateParamsCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUpdateParamsCommandBuilder {
    params: Option<Value>,
    request_id: Option<String>,
    sub_id: Option<String>,
    r#type: Option<WsUpdateParamsCommandType>,
}

impl WsUpdateParamsCommandBuilder {
    pub fn params(mut self, value: Value) -> Self {
        self.params = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn sub_id(mut self, value: impl Into<String>) -> Self {
        self.sub_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsUpdateParamsCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsUpdateParamsCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sub_id`](WsUpdateParamsCommandBuilder::sub_id)
    /// - [`r#type`](WsUpdateParamsCommandBuilder::r#type)
    pub fn build(self) -> Result<WsUpdateParamsCommand, BuildError> {
        Ok(WsUpdateParamsCommand {
            params: self.params,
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
