pub use crate::prelude::*;

/// Query parameters for wallet_token_pnl
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletTokenPnlQueryRequest {
    #[serde(rename = "timeRange")]
    pub time_range: TokenTimeRange,
}

impl WalletTokenPnlQueryRequest {
    pub fn builder() -> WalletTokenPnlQueryRequestBuilder {
        <WalletTokenPnlQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletTokenPnlQueryRequestBuilder {
    time_range: Option<TokenTimeRange>,
}

impl WalletTokenPnlQueryRequestBuilder {
    pub fn time_range(mut self, value: TokenTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletTokenPnlQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`time_range`](WalletTokenPnlQueryRequestBuilder::time_range)
    pub fn build(self) -> Result<WalletTokenPnlQueryRequest, BuildError> {
        Ok(WalletTokenPnlQueryRequest {
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
        })
    }
}
