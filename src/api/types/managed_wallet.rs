pub use crate::prelude::*;

/// A managed wallet portfolio containing its address, currently held assets, and their total value in US dollars.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ManagedWallet {
    /// Address of the managed wallet.
    pub address: Address,
    /// Complete current asset holdings with positive balances. Assets with zero balances are omitted.
    pub assets: Vec<WalletAsset>,
    /// Combined value of the wallet's assets, in USD.
    #[serde(rename = "totalValueUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_value_usd: f64,
}

impl ManagedWallet {
    pub fn builder() -> ManagedWalletBuilder {
        <ManagedWalletBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ManagedWalletBuilder {
    address: Option<Address>,
    assets: Option<Vec<WalletAsset>>,
    total_value_usd: Option<f64>,
}

impl ManagedWalletBuilder {
    pub fn address(mut self, value: Address) -> Self {
        self.address = Some(value);
        self
    }

    pub fn assets(mut self, value: Vec<WalletAsset>) -> Self {
        self.assets = Some(value);
        self
    }

    pub fn total_value_usd(mut self, value: f64) -> Self {
        self.total_value_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ManagedWallet`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address`](ManagedWalletBuilder::address)
    /// - [`assets`](ManagedWalletBuilder::assets)
    /// - [`total_value_usd`](ManagedWalletBuilder::total_value_usd)
    pub fn build(self) -> Result<ManagedWallet, BuildError> {
        Ok(ManagedWallet {
            address: self
                .address
                .ok_or_else(|| BuildError::missing_field("address"))?,
            assets: self
                .assets
                .ok_or_else(|| BuildError::missing_field("assets"))?,
            total_value_usd: self
                .total_value_usd
                .ok_or_else(|| BuildError::missing_field("total_value_usd"))?,
        })
    }
}
