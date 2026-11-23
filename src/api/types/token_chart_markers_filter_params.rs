pub use crate::prelude::*;

/// Optional filters for a chart-markers subscription. Omit a filter to disable it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenChartMarkersFilterParams {
    /// Show only markers from wallets you track. Requires an authenticated connection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curated: Option<bool>,
    /// Whether to include outlier swaps. Defaults to `false`.
    #[serde(rename = "includeOutlier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_outlier: Option<bool>,
    /// Inclusive upper bound for a marker’s USD amount. Omit it for no upper bound.
    #[serde(rename = "maxUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_usd: Option<String>,
    /// Inclusive lower bound for a marker’s USD amount. Defaults to 10.
    #[serde(rename = "minUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_usd: Option<String>,
    /// Return only buys or only sells. Omit it for both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<SwapType>,
    /// Restricts markers to swaps from this wallet. Matching is case-insensitive.
    #[serde(rename = "walletAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_address: Option<Address>,
}

impl TokenChartMarkersFilterParams {
    pub fn builder() -> TokenChartMarkersFilterParamsBuilder {
        <TokenChartMarkersFilterParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenChartMarkersFilterParamsBuilder {
    curated: Option<bool>,
    include_outlier: Option<bool>,
    max_usd: Option<String>,
    min_usd: Option<String>,
    side: Option<SwapType>,
    wallet_address: Option<Address>,
}

impl TokenChartMarkersFilterParamsBuilder {
    pub fn curated(mut self, value: bool) -> Self {
        self.curated = Some(value);
        self
    }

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

    /// Consumes the builder and constructs a [`TokenChartMarkersFilterParams`].
    pub fn build(self) -> Result<TokenChartMarkersFilterParams, BuildError> {
        Ok(TokenChartMarkersFilterParams {
            curated: self.curated,
            include_outlier: self.include_outlier,
            max_usd: self.max_usd,
            min_usd: self.min_usd,
            side: self.side,
            wallet_address: self.wallet_address,
        })
    }
}
