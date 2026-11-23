pub use crate::prelude::*;

/// Result of starting or continuing Telegram phone-number login. The `message` indicates whether a verification code was sent or the Telegram session was authenticated.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TgLoginStartResponse {
    /// `CODE_SENT` means a code was sent and login must continue; `LOGIN_SUCCESS` means the session is already authenticated.
    pub message: TgLoginStatus,
}

impl TgLoginStartResponse {
    pub fn builder() -> TgLoginStartResponseBuilder {
        <TgLoginStartResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgLoginStartResponseBuilder {
    message: Option<TgLoginStatus>,
}

impl TgLoginStartResponseBuilder {
    pub fn message(mut self, value: TgLoginStatus) -> Self {
        self.message = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TgLoginStartResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](TgLoginStartResponseBuilder::message)
    pub fn build(self) -> Result<TgLoginStartResponse, BuildError> {
        Ok(TgLoginStartResponse {
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
