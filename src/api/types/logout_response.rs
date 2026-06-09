pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct LogoutResponse {
    pub message: LogoutStatus,
}

impl LogoutResponse {
    pub fn builder() -> LogoutResponseBuilder {
        <LogoutResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LogoutResponseBuilder {
    message: Option<LogoutStatus>,
}

impl LogoutResponseBuilder {
    pub fn message(mut self, value: LogoutStatus) -> Self {
        self.message = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LogoutResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](LogoutResponseBuilder::message)
    pub fn build(self) -> Result<LogoutResponse, BuildError> {
        Ok(LogoutResponse {
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
