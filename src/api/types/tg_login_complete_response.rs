pub use crate::prelude::*;

/// Response reporting the outcome of the Telegram login flow.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TgLoginCompleteResponse {
    /// Telegram login status: `CODE_SENT` means Telegram sent a verification code; `LOGIN_SUCCESS` means the user was successfully authenticated.
    pub message: TgLoginStatus,
}

impl TgLoginCompleteResponse {
    pub fn builder() -> TgLoginCompleteResponseBuilder {
        <TgLoginCompleteResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgLoginCompleteResponseBuilder {
    message: Option<TgLoginStatus>,
}

impl TgLoginCompleteResponseBuilder {
    pub fn message(mut self, value: TgLoginStatus) -> Self {
        self.message = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TgLoginCompleteResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](TgLoginCompleteResponseBuilder::message)
    pub fn build(self) -> Result<TgLoginCompleteResponse, BuildError> {
        Ok(TgLoginCompleteResponse {
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
