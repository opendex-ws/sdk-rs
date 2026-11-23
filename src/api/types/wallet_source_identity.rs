pub use crate::prelude::*;

/// Identifies a wallet source by its shared source fields, chain, and wallet address.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletSourceIdentity {
    #[serde(flatten)]
    pub watchlist_source_base_fields: WatchlistSourceBase,
    /// Chain containing the wallet address.
    pub chain: WalletSourceIdentityChain,
    /// Address of the wallet.
    #[serde(rename = "walletAddress")]
    pub wallet_address: Address,
}

impl WalletSourceIdentity {
    pub fn builder() -> WalletSourceIdentityBuilder {
        <WalletSourceIdentityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletSourceIdentityBuilder {
    watchlist_source_base_fields: Option<WatchlistSourceBase>,
    chain: Option<WalletSourceIdentityChain>,
    wallet_address: Option<Address>,
}

impl WalletSourceIdentityBuilder {
    pub fn watchlist_source_base_fields(mut self, value: WatchlistSourceBase) -> Self {
        self.watchlist_source_base_fields = Some(value);
        self
    }

    pub fn chain(mut self, value: WalletSourceIdentityChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletSourceIdentity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`watchlist_source_base_fields`](WalletSourceIdentityBuilder::watchlist_source_base_fields)
    /// - [`chain`](WalletSourceIdentityBuilder::chain)
    /// - [`wallet_address`](WalletSourceIdentityBuilder::wallet_address)
    pub fn build(self) -> Result<WalletSourceIdentity, BuildError> {
        Ok(WalletSourceIdentity {
            watchlist_source_base_fields: self
                .watchlist_source_base_fields
                .ok_or_else(|| BuildError::missing_field("watchlist_source_base_fields"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            wallet_address: self
                .wallet_address
                .ok_or_else(|| BuildError::missing_field("wallet_address"))?,
        })
    }
}
