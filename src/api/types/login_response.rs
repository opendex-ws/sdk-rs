pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct LoginResponse {
    pub message: LoginStatus,
}

impl LoginResponse {
    pub fn builder() -> LoginResponseBuilder {
        <LoginResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LoginResponseBuilder {
    message: Option<LoginStatus>,
}

impl LoginResponseBuilder {
    pub fn message(mut self, value: LoginStatus) -> Self {
        self.message = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LoginResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](LoginResponseBuilder::message)
    pub fn build(self) -> Result<LoginResponse, BuildError> {
        Ok(LoginResponse {
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
