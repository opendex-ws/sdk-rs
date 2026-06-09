pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsClientMessageToken {
    #[serde(default)]
    pub token: String,
    pub r#type: WsClientMessageTokenType,
}

impl WsClientMessageToken {
    pub fn builder() -> WsClientMessageTokenBuilder {
        <WsClientMessageTokenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsClientMessageTokenBuilder {
    token: Option<String>,
    r#type: Option<WsClientMessageTokenType>,
}

impl WsClientMessageTokenBuilder {
    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsClientMessageTokenType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsClientMessageToken`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token`](WsClientMessageTokenBuilder::token)
    /// - [`r#type`](WsClientMessageTokenBuilder::r#type)
    pub fn build(self) -> Result<WsClientMessageToken, BuildError> {
        Ok(WsClientMessageToken {
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
