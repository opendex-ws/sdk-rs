pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReferrerResponse {
    #[serde(rename = "userId")]
    #[serde(default)]
    pub user_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default)]
    pub wallets: Vec<ReferrerWallet>,
}

impl ReferrerResponse {
    pub fn builder() -> ReferrerResponseBuilder {
        <ReferrerResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReferrerResponseBuilder {
    user_id: Option<String>,
    username: Option<String>,
    wallets: Option<Vec<ReferrerWallet>>,
}

impl ReferrerResponseBuilder {
    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    pub fn wallets(mut self, value: Vec<ReferrerWallet>) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReferrerResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_id`](ReferrerResponseBuilder::user_id)
    /// - [`wallets`](ReferrerResponseBuilder::wallets)
    pub fn build(self) -> Result<ReferrerResponse, BuildError> {
        Ok(ReferrerResponse {
            user_id: self
                .user_id
                .ok_or_else(|| BuildError::missing_field("user_id"))?,
            username: self.username,
            wallets: self
                .wallets
                .ok_or_else(|| BuildError::missing_field("wallets"))?,
        })
    }
}
