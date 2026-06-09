pub use crate::prelude::*;

/// Query parameters for wallet_token_swaps
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WalletTokenSwapsQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl WalletTokenSwapsQueryRequest {
    pub fn builder() -> WalletTokenSwapsQueryRequestBuilder {
        <WalletTokenSwapsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletTokenSwapsQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl WalletTokenSwapsQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletTokenSwapsQueryRequest`].
    pub fn build(self) -> Result<WalletTokenSwapsQueryRequest, BuildError> {
        Ok(WalletTokenSwapsQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
