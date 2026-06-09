pub use crate::prelude::*;

/// Query parameters for wallet_swaps
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WalletSwapsQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl WalletSwapsQueryRequest {
    pub fn builder() -> WalletSwapsQueryRequestBuilder {
        <WalletSwapsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletSwapsQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl WalletSwapsQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletSwapsQueryRequest`].
    pub fn build(self) -> Result<WalletSwapsQueryRequest, BuildError> {
        Ok(WalletSwapsQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
