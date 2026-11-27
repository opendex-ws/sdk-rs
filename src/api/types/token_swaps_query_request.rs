pub use crate::prelude::*;

/// Query parameters for token_swaps
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenSwapsQueryRequest {
    /// Maximum swaps in the page. Defaults to 50 and is capped at 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Cursor from a previous page. Omit it for the first page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Only return swaps in this direction. Omit it to include both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<SwapType>,
    /// Inclusive minimum swap value in USD. Omit it for no minimum.
    #[serde(rename = "minUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_usd: Option<f64>,
    /// Inclusive maximum swap value in USD. Omit it for no maximum.
    #[serde(rename = "maxUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_usd: Option<f64>,
    /// Only return swaps made by this wallet. Omit it to include every wallet.
    #[serde(rename = "walletAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet_address: Option<WalletAddress>,
    /// Whether to include swaps flagged as outliers. Defaults to `false`.
    #[serde(rename = "includeOutlier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_outlier: Option<bool>,
    /// Chain the token is on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<i64>,
}

impl TokenSwapsQueryRequest {
    pub fn builder() -> TokenSwapsQueryRequestBuilder {
        <TokenSwapsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSwapsQueryRequestBuilder {
    limit: Option<i64>,
    cursor: Option<String>,
    side: Option<SwapType>,
    min_usd: Option<f64>,
    max_usd: Option<f64>,
    wallet_address: Option<WalletAddress>,
    include_outlier: Option<bool>,
    from: Option<i64>,
}

impl TokenSwapsQueryRequestBuilder {
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn side(mut self, value: SwapType) -> Self {
        self.side = Some(value);
        self
    }

    pub fn min_usd(mut self, value: f64) -> Self {
        self.min_usd = Some(value);
        self
    }

    pub fn max_usd(mut self, value: f64) -> Self {
        self.max_usd = Some(value);
        self
    }

    pub fn wallet_address(mut self, value: WalletAddress) -> Self {
        self.wallet_address = Some(value);
        self
    }

    pub fn include_outlier(mut self, value: bool) -> Self {
        self.include_outlier = Some(value);
        self
    }

    pub fn from(mut self, value: i64) -> Self {
        self.from = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenSwapsQueryRequest`].
    pub fn build(self) -> Result<TokenSwapsQueryRequest, BuildError> {
        Ok(TokenSwapsQueryRequest {
            limit: self.limit,
            cursor: self.cursor,
            side: self.side,
            min_usd: self.min_usd,
            max_usd: self.max_usd,
            wallet_address: self.wallet_address,
            include_outlier: self.include_outlier,
            from: self.from,
        })
    }
}

