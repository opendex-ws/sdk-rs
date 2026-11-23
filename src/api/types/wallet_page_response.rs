pub use crate::prelude::*;

/// Paginated response with page metadata and wallet data when available.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WalletPageResponse {
    /// Pagination metadata and failure information for each source for the requested page.
    pub meta: PageMeta,
    /// JWT issued by wallet-connect sign-in. Omitted from `GET` wallet-page responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// The user's wallets and their assets, or `null` when the source fails. An empty result means the user has no wallets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<UserWalletsResponse>,
}

impl WalletPageResponse {
    pub fn builder() -> WalletPageResponseBuilder {
        <WalletPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletPageResponseBuilder {
    meta: Option<PageMeta>,
    token: Option<String>,
    wallets: Option<UserWalletsResponse>,
}

impl WalletPageResponseBuilder {
    pub fn meta(mut self, value: PageMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = Some(value.into());
        self
    }

    pub fn wallets(mut self, value: UserWalletsResponse) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletPageResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`meta`](WalletPageResponseBuilder::meta)
    pub fn build(self) -> Result<WalletPageResponse, BuildError> {
        Ok(WalletPageResponse {
            meta: self.meta.ok_or_else(|| BuildError::missing_field("meta"))?,
            token: self.token,
            wallets: self.wallets,
        })
    }
}
