pub use crate::prelude::*;

/// Optional filters and cursor-pagination controls for listing token swaps.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenSwapsQuery {
    /// Page to fetch. Omit it for the first page, then send the returned `nextCursor` or `prevCursor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Oldest swap to include, unix seconds.
    ///
    /// Omit it and the route keeps returning the latest page, never older
    /// than 30 days. A cursor that walks past that line returns an empty
    /// page. A `from` inside the 30 days filters the page. A `from` older
    /// than 30 days returns `HISTORY_DOWNLOAD_REQUIRED`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<i64>,
    /// Set to `true` to include swaps marked as outliers. When omitted or `false`, outlier swaps are excluded.
    #[serde(rename = "includeOutlier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_outlier: Option<bool>,
    /// Maximum swaps in the page. Defaults to 50, capped at 100. `0` returns an empty page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Largest swap value in USD to include. Omit it for no upper bound.
    #[serde(rename = "maxUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_usd: Option<f64>,
    /// Smallest swap value in USD to include. Omit it for no lower bound.
    #[serde(rename = "minUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_usd: Option<f64>,
    /// Only return buys or only sells. Omit it for both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<SwapType>,
    /// Only return swaps made by this wallet. Omit it for every wallet.
    #[serde(rename = "walletAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_address: Option<WalletAddress>,
}

impl TokenSwapsQuery {
    pub fn builder() -> TokenSwapsQueryBuilder {
        <TokenSwapsQueryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSwapsQueryBuilder {
    cursor: Option<String>,
    from: Option<i64>,
    include_outlier: Option<bool>,
    limit: Option<i64>,
    max_usd: Option<f64>,
    min_usd: Option<f64>,
    side: Option<SwapType>,
    wallet_address: Option<WalletAddress>,
}

impl TokenSwapsQueryBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn from(mut self, value: i64) -> Self {
        self.from = Some(value);
        self
    }

    pub fn include_outlier(mut self, value: bool) -> Self {
        self.include_outlier = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn max_usd(mut self, value: f64) -> Self {
        self.max_usd = Some(value);
        self
    }

    pub fn min_usd(mut self, value: f64) -> Self {
        self.min_usd = Some(value);
        self
    }

    pub fn side(mut self, value: SwapType) -> Self {
        self.side = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: WalletAddress) -> Self {
        self.wallet_address = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenSwapsQuery`].
    pub fn build(self) -> Result<TokenSwapsQuery, BuildError> {
        Ok(TokenSwapsQuery {
            cursor: self.cursor,
            from: self.from,
            include_outlier: self.include_outlier,
            limit: self.limit,
            max_usd: self.max_usd,
            min_usd: self.min_usd,
            side: self.side,
            wallet_address: self.wallet_address,
        })
    }
}
