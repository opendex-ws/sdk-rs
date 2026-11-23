pub use crate::prelude::*;

/// Wallet asset data with the block height at which the balance was observed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WalletAssetUpdate {
    #[serde(flatten)]
    pub wallet_asset_fields: WalletAsset,
    /// Chain block height the balance was read at, not a timestamp.
    #[serde(rename = "blockNumber")]
    pub block_number: i64,
}

impl WalletAssetUpdate {
    pub fn builder() -> WalletAssetUpdateBuilder {
        <WalletAssetUpdateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletAssetUpdateBuilder {
    wallet_asset_fields: Option<WalletAsset>,
    block_number: Option<i64>,
}

impl WalletAssetUpdateBuilder {
    pub fn wallet_asset_fields(mut self, value: WalletAsset) -> Self {
        self.wallet_asset_fields = Some(value);
        self
    }

    pub fn block_number(mut self, value: i64) -> Self {
        self.block_number = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletAssetUpdate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`wallet_asset_fields`](WalletAssetUpdateBuilder::wallet_asset_fields)
    /// - [`block_number`](WalletAssetUpdateBuilder::block_number)
    pub fn build(self) -> Result<WalletAssetUpdate, BuildError> {
        Ok(WalletAssetUpdate {
            wallet_asset_fields: self
                .wallet_asset_fields
                .ok_or_else(|| BuildError::missing_field("wallet_asset_fields"))?,
            block_number: self
                .block_number
                .ok_or_else(|| BuildError::missing_field("block_number"))?,
        })
    }
}
