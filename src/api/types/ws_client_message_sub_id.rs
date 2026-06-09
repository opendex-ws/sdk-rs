pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsClientMessageSubId {
    #[serde(rename = "subId")]
    #[serde(default)]
    pub sub_id: String,
    pub r#type: WsClientMessageSubIdType,
}

impl WsClientMessageSubId {
    pub fn builder() -> WsClientMessageSubIdBuilder {
        <WsClientMessageSubIdBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsClientMessageSubIdBuilder {
    sub_id: Option<String>,
    r#type: Option<WsClientMessageSubIdType>,
}

impl WsClientMessageSubIdBuilder {
    pub fn sub_id(mut self, value: impl Into<String>) -> Self {
        self.sub_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsClientMessageSubIdType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsClientMessageSubId`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sub_id`](WsClientMessageSubIdBuilder::sub_id)
    /// - [`r#type`](WsClientMessageSubIdBuilder::r#type)
    pub fn build(self) -> Result<WsClientMessageSubId, BuildError> {
        Ok(WsClientMessageSubId {
            sub_id: self
                .sub_id
                .ok_or_else(|| BuildError::missing_field("sub_id"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
