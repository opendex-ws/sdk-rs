pub use crate::prelude::*;

/// Query parameters for v2_wallet_tokens
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct V2WalletTokensQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(rename = "timeRange")]
    pub time_range: TokenTimeRange,
    #[serde(rename = "isActive")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

impl V2WalletTokensQueryRequest {
    pub fn builder() -> V2WalletTokensQueryRequestBuilder {
        <V2WalletTokensQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct V2WalletTokensQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
    time_range: Option<TokenTimeRange>,
    is_active: Option<bool>,
}

impl V2WalletTokensQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn time_range(mut self, value: TokenTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    pub fn is_active(mut self, value: bool) -> Self {
        self.is_active = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`V2WalletTokensQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`time_range`](V2WalletTokensQueryRequestBuilder::time_range)
    pub fn build(self) -> Result<V2WalletTokensQueryRequest, BuildError> {
        Ok(V2WalletTokensQueryRequest {
            page: self.page,
            limit: self.limit,
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
            is_active: self.is_active,
        })
    }
}
