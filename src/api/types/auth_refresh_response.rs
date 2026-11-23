pub use crate::prelude::*;

/// Response containing a newly issued authentication token for the currently authenticated user.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AuthRefreshResponse {
    /// Newly issued JWT authentication token. Send it as `Authorization: Bearer <token>` on authenticated requests.
    pub token: String,
}

impl AuthRefreshResponse {
    pub fn builder() -> AuthRefreshResponseBuilder {
        <AuthRefreshResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AuthRefreshResponseBuilder {
    token: Option<String>,
}

impl AuthRefreshResponseBuilder {
    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AuthRefreshResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token`](AuthRefreshResponseBuilder::token)
    pub fn build(self) -> Result<AuthRefreshResponse, BuildError> {
        Ok(AuthRefreshResponse {
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
        })
    }
}
