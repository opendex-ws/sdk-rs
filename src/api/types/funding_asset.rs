pub use crate::prelude::*;

/// An asset moved by a funding transfer.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FundingAsset {
    /// Decimals the asset uses on chain.
    pub decimals: i64,
    /// Mint address of the token. Absent for native SOL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mint: Option<String>,
    /// Ticker symbol of the asset.
    pub symbol: String,
}

impl FundingAsset {
    pub fn builder() -> FundingAssetBuilder {
        <FundingAssetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FundingAssetBuilder {
    decimals: Option<i64>,
    mint: Option<String>,
    symbol: Option<String>,
}

impl FundingAssetBuilder {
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

    /// Consumes the builder and constructs a [`FundingAsset`].
    /// This method will fail if any of the following fields are not set:
    /// - [`decimals`](FundingAssetBuilder::decimals)
    /// - [`symbol`](FundingAssetBuilder::symbol)
    pub fn build(self) -> Result<FundingAsset, BuildError> {
        Ok(FundingAsset {
            decimals: self
                .decimals
                .ok_or_else(|| BuildError::missing_field("decimals"))?,
            mint: self.mint,
            symbol: self
                .symbol
                .ok_or_else(|| BuildError::missing_field("symbol"))?,
        })
    }
}
