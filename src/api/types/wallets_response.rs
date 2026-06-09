pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WalletsResponse {
    #[serde(default)]
    pub wallets: Vec<WalletResponse>,
}

impl WalletsResponse {
    pub fn builder() -> WalletsResponseBuilder {
        <WalletsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletsResponseBuilder {
    wallets: Option<Vec<WalletResponse>>,
}

impl WalletsResponseBuilder {
    pub fn wallets(mut self, value: Vec<WalletResponse>) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`wallets`](WalletsResponseBuilder::wallets)
    pub fn build(self) -> Result<WalletsResponse, BuildError> {
        Ok(WalletsResponse {
            wallets: self
                .wallets
                .ok_or_else(|| BuildError::missing_field("wallets"))?,
        })
    }
}
