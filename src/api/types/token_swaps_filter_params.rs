pub use crate::prelude::*;

/// Optional filters for a token-swaps subscription. Omit a filter to disable that criterion; supplied filters restrict results by trading side, USD amount, originating wallet, or outlier status.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenSwapsFilterParams {
    /// Whether to include outlier swaps. Omit this property, or set it to `false`, to exclude outliers; set it to `true` to include them. Explicit `null` is rejected.
    #[serde(rename = "includeOutlier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_outlier: Option<bool>,
    /// Inclusive upper bound for a swap’s USD amount. Supply a number or decimal string; omit it or set it to `null` for no upper bound. Values above the bound are excluded. An invalid decimal is rejected.
    #[serde(rename = "maxUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_usd: Option<String>,
    /// Inclusive lower bound for a swap’s USD amount. Supply a number or decimal string; omit it or set it to `null` for no lower bound. Values below the bound are excluded. An invalid decimal is rejected.
    #[serde(rename = "minUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_usd: Option<String>,
    /// Return only buys or only sells. Omit it for both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<SwapType>,
    /// Restricts results to swaps originating from this wallet address. Matching is case-insensitive. Omit this property to allow all wallets. Empty, whitespace-only, or explicit `null` values are rejected.
    #[serde(rename = "walletAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_address: Option<Address>,
}

impl TokenSwapsFilterParams {
    pub fn builder() -> TokenSwapsFilterParamsBuilder {
        <TokenSwapsFilterParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSwapsFilterParamsBuilder {
    include_outlier: Option<bool>,
    max_usd: Option<String>,
    min_usd: Option<String>,
    side: Option<SwapType>,
    wallet_address: Option<Address>,
}

impl TokenSwapsFilterParamsBuilder {
    pub fn include_outlier(mut self, value: bool) -> Self {
        self.include_outlier = Some(value);
        self
    }

    pub fn max_usd(mut self, value: impl Into<String>) -> Self {
        self.max_usd = Some(value.into());
        self
    }

    pub fn min_usd(mut self, value: impl Into<String>) -> Self {
        self.min_usd = Some(value.into());
        self
    }

    pub fn side(mut self, value: SwapType) -> Self {
        self.side = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: Address) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenSwapsFilterParams`].
    pub fn build(self) -> Result<TokenSwapsFilterParams, BuildError> {
        Ok(TokenSwapsFilterParams {
            include_outlier: self.include_outlier,
            max_usd: self.max_usd,
            min_usd: self.min_usd,
            side: self.side,
            wallet_address: self.wallet_address,
        })
    }
}
