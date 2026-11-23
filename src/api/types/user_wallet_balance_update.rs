pub use crate::prelude::*;

/// Identifies the wallet and supported chain for a `USER_BALANCE` WebSocket update and provides the changed asset balances.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserWalletBalanceUpdate {
    /// Changed asset balances, including zero-balance removal signals, with their block heights.
    pub assets: Vec<WalletAssetUpdate>,
    /// Chain the wallet is on.
    pub chain: UserWalletBalanceUpdateChain,
    /// Address of the wallet whose balances changed.
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl UserWalletBalanceUpdate {
    pub fn builder() -> UserWalletBalanceUpdateBuilder {
        <UserWalletBalanceUpdateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserWalletBalanceUpdateBuilder {
    assets: Option<Vec<WalletAssetUpdate>>,
    chain: Option<UserWalletBalanceUpdateChain>,
    wallet_address: Option<Address>,
}

impl UserWalletBalanceUpdateBuilder {
    pub fn assets(mut self, value: Vec<WalletAssetUpdate>) -> Self {
        self.assets = Some(value);
        self
    }

    pub fn chain(mut self, value: UserWalletBalanceUpdateChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserWalletBalanceUpdate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`assets`](UserWalletBalanceUpdateBuilder::assets)
    /// - [`chain`](UserWalletBalanceUpdateBuilder::chain)
    /// - [`wallet_address`](UserWalletBalanceUpdateBuilder::wallet_address)
    pub fn build(self) -> Result<UserWalletBalanceUpdate, BuildError> {
        Ok(UserWalletBalanceUpdate {
            assets: self
                .assets
                .ok_or_else(|| BuildError::missing_field("assets"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
