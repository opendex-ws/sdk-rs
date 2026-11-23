pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletTransferAsset {
    /// Whether the asset is native SOL or a token.
    #[serde(rename = "assetKind")]
    pub asset_kind: WalletTransferAssetAssetKind,
    /// Decimals the asset uses on chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decimals: Option<i64>,
    /// Mint address of the token. Absent for native SOL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint: Option<String>,
    /// Ticker symbol of the asset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
}

impl WalletTransferAsset {
    pub fn builder() -> WalletTransferAssetBuilder {
        <WalletTransferAssetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletTransferAssetBuilder {
    asset_kind: Option<WalletTransferAssetAssetKind>,
    decimals: Option<i64>,
    mint: Option<String>,
    symbol: Option<String>,
}

impl WalletTransferAssetBuilder {
    pub fn asset_kind(mut self, value: WalletTransferAssetAssetKind) -> Self {
        self.asset_kind = Some(value);
        self
    }

    pub fn decimals(mut self, value: i64) -> Self {
        self.decimals = Some(value);
        self
    }

    pub fn mint(mut self, value: impl Into<String>) -> Self {
        self.mint = Some(value.into());
        self
    }

    pub fn symbol(mut self, value: impl Into<String>) -> Self {
        self.symbol = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WalletTransferAsset`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_kind`](WalletTransferAssetBuilder::asset_kind)
    pub fn build(self) -> Result<WalletTransferAsset, BuildError> {
        Ok(WalletTransferAsset {
            asset_kind: self
                .asset_kind
                .ok_or_else(|| BuildError::missing_field("asset_kind"))?,
            decimals: self.decimals,
            mint: self.mint,
            symbol: self.symbol,
        })
    }
}
