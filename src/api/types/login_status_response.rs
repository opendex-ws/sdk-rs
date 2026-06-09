pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LoginStatusResponse {
    #[serde(rename = "loggedIn")]
    #[serde(default)]
    pub logged_in: bool,
}

impl LoginStatusResponse {
    pub fn builder() -> LoginStatusResponseBuilder {
        <LoginStatusResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LoginStatusResponseBuilder {
    logged_in: Option<bool>,
}

impl LoginStatusResponseBuilder {
    pub fn logged_in(mut self, value: bool) -> Self {
        self.logged_in = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LoginStatusResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`logged_in`](LoginStatusResponseBuilder::logged_in)
    pub fn build(self) -> Result<LoginStatusResponse, BuildError> {
        Ok(LoginStatusResponse {
            logged_in: self
                .logged_in
                .ok_or_else(|| BuildError::missing_field("logged_in"))?,
        })
    }
}
