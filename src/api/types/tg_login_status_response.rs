pub use crate::prelude::*;

/// Reports whether the user's server-managed Telegram session is currently authenticated.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TgLoginStatusResponse {
    /// Whether the user has a valid Telegram session.
    #[serde(rename = "loggedIn")]
    pub logged_in: bool,
}

impl TgLoginStatusResponse {
    pub fn builder() -> TgLoginStatusResponseBuilder {
        <TgLoginStatusResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TgLoginStatusResponseBuilder {
    logged_in: Option<bool>,
}

impl TgLoginStatusResponseBuilder {
    pub fn logged_in(mut self, value: bool) -> Self {
        self.logged_in = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TgLoginStatusResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`logged_in`](TgLoginStatusResponseBuilder::logged_in)
    pub fn build(self) -> Result<TgLoginStatusResponse, BuildError> {
        Ok(TgLoginStatusResponse {
            logged_in: self
                .logged_in
                .ok_or_else(|| BuildError::missing_field("logged_in"))?,
        })
    }
}
