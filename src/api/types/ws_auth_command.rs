pub use crate::prelude::*;

/// Authenticate the current WebSocket connection with a JWT and establish the user context required for authenticated topics.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsAuthCommand {
    /// JWT obtained through the API authentication flow, used to authenticate the WebSocket connection.
    pub token: String,
    /// Authentication command discriminator. Always set this field to `auth`.
    pub r#type: WsAuthCommandType,
}

impl WsAuthCommand {
    pub fn builder() -> WsAuthCommandBuilder {
        <WsAuthCommandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsAuthCommandBuilder {
    token: Option<String>,
    r#type: Option<WsAuthCommandType>,
}

impl WsAuthCommandBuilder {
    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: WsAuthCommandType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsAuthCommand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token`](WsAuthCommandBuilder::token)
    /// - [`r#type`](WsAuthCommandBuilder::r#type)
    pub fn build(self) -> Result<WsAuthCommand, BuildError> {
        Ok(WsAuthCommand {
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
