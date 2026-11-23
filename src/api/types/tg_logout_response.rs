pub use crate::prelude::*;

/// Response containing the result of ending the user's server-managed Telegram session.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TgLogoutResponse {
    /// `LOGOUT_SUCCESS` means a session was ended; `NOT_LOGGED_IN` means there was none.
    pub message: TgLogoutStatus,
}

impl TgLogoutResponse {
    pub fn builder() -> TgLogoutResponseBuilder {
        <TgLogoutResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgLogoutResponseBuilder {
    message: Option<TgLogoutStatus>,
}

impl TgLogoutResponseBuilder {
    pub fn message(mut self, value: TgLogoutStatus) -> Self {
        self.message = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TgLogoutResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](TgLogoutResponseBuilder::message)
    pub fn build(self) -> Result<TgLogoutResponse, BuildError> {
        Ok(TgLogoutResponse {
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
