pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsClientMessageThree {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<WsClientMessageThreeAction>,
    #[serde(rename = "sessionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    pub r#type: WsClientMessageThreeType,
}

impl WsClientMessageThree {
    pub fn builder() -> WsClientMessageThreeBuilder {
        <WsClientMessageThreeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsClientMessageThreeBuilder {
    action: Option<WsClientMessageThreeAction>,
    session_id: Option<String>,
    password: Option<String>,
    r#type: Option<WsClientMessageThreeType>,
}

impl WsClientMessageThreeBuilder {
    pub fn action(mut self, value: WsClientMessageThreeAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn session_id(mut self, value: impl Into<String>) -> Self {
        self.session_id = Some(value.into());
        self
    }

    pub fn password(mut self, value: impl Into<String>) -> Self {
        self.password = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsClientMessageThreeType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsClientMessageThree`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](WsClientMessageThreeBuilder::r#type)
    pub fn build(self) -> Result<WsClientMessageThree, BuildError> {
        Ok(WsClientMessageThree {
            action: self.action,
            session_id: self.session_id,
            password: self.password,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
