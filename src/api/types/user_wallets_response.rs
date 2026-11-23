pub use crate::prelude::*;

/// Complete current snapshot of the user's application-managed wallets, connected external wallets, and their combined asset value in USD. Wallet asset lists omit zero balances.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UserWalletsResponse {
    /// Wallets the application manages for the user, keyed by chain.
    #[serde(rename = "appWallets")]
    pub app_wallets: HashMap<String, ManagedWallet>,
    /// External wallets the user has connected.
    #[serde(rename = "connectedWallets")]
    pub connected_wallets: Vec<ConnectedWallet>,
    /// Combined value of every wallet's assets, in USD.
    #[serde(rename = "totalAssetsUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_assets_usd: f64,
}

impl UserWalletsResponse {
    pub fn builder() -> UserWalletsResponseBuilder {
        <UserWalletsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserWalletsResponseBuilder {
    app_wallets: Option<HashMap<String, ManagedWallet>>,
    connected_wallets: Option<Vec<ConnectedWallet>>,
    total_assets_usd: Option<f64>,
}

impl UserWalletsResponseBuilder {
    pub fn app_wallets(mut self, value: HashMap<String, ManagedWallet>) -> Self {
        self.app_wallets = Some(value);
        self
    }

    pub fn connected_wallets(mut self, value: Vec<ConnectedWallet>) -> Self {
        self.connected_wallets = Some(value);
        self
    }

    pub fn total_assets_usd(mut self, value: f64) -> Self {
        self.total_assets_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserWalletsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`app_wallets`](UserWalletsResponseBuilder::app_wallets)
    /// - [`connected_wallets`](UserWalletsResponseBuilder::connected_wallets)
    /// - [`total_assets_usd`](UserWalletsResponseBuilder::total_assets_usd)
    pub fn build(self) -> Result<UserWalletsResponse, BuildError> {
        Ok(UserWalletsResponse {
            app_wallets: self
                .app_wallets
                .ok_or_else(|| BuildError::missing_field("app_wallets"))?,
            connected_wallets: self
                .connected_wallets
                .ok_or_else(|| BuildError::missing_field("connected_wallets"))?,
            total_assets_usd: self
                .total_assets_usd
                .ok_or_else(|| BuildError::missing_field("total_assets_usd"))?,
        })
    }
}
