pub use crate::prelude::*;

/// A connected chain wallet, including its network, address, reported assets, and total asset value in USD.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConnectedWallet {
    /// Address of the connected wallet.
    pub address: Address,
    /// Complete current asset holdings with positive balances. Assets with zero balances are omitted.
    pub assets: Vec<WalletAsset>,
    /// Chain the wallet is on.
    pub chain: ConnectedWalletChain,
    /// Combined value of the wallet's assets, in USD.
    #[serde(rename = "totalValueUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_value_usd: f64,
}

impl ConnectedWallet {
    pub fn builder() -> ConnectedWalletBuilder {
        <ConnectedWalletBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConnectedWalletBuilder {
    address: Option<Address>,
    assets: Option<Vec<WalletAsset>>,
    chain: Option<ConnectedWalletChain>,
    total_value_usd: Option<f64>,
}

impl ConnectedWalletBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn assets(mut self, value: Vec<WalletAsset>) -> Self {
        self.assets = Some(value);
        self
    }

    pub fn chain(mut self, value: ConnectedWalletChain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn total_value_usd(mut self, value: f64) -> Self {
        self.total_value_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConnectedWallet`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](ConnectedWalletBuilder::address)
    /// - [`assets`](ConnectedWalletBuilder::assets)
    /// - [`chain`](ConnectedWalletBuilder::chain)
    /// - [`total_value_usd`](ConnectedWalletBuilder::total_value_usd)
    pub fn build(self) -> Result<ConnectedWallet, BuildError> {
        Ok(ConnectedWallet {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            assets: self
                .assets
                .ok_or_else(|| BuildError::missing_field("assets"))?,
            chain: self
                .chain
                .ok_or_else(|| BuildError::missing_field("chain"))?,
            total_value_usd: self
                .total_value_usd
                .ok_or_else(|| BuildError::missing_field("total_value_usd"))?,
        })
    }
}
