pub use crate::prelude::*;

/// Query parameters for wallet_overview
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletOverviewQueryRequest {
    #[serde(rename = "timeRange")]
    pub time_range: WalletTimeRange,
}

impl WalletOverviewQueryRequest {
    pub fn builder() -> WalletOverviewQueryRequestBuilder {
        <WalletOverviewQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletOverviewQueryRequestBuilder {
    time_range: Option<WalletTimeRange>,
}

impl WalletOverviewQueryRequestBuilder {
    pub fn time_range(mut self, value: WalletTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletOverviewQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`time_range`](WalletOverviewQueryRequestBuilder::time_range)
    pub fn build(self) -> Result<WalletOverviewQueryRequest, BuildError> {
        Ok(WalletOverviewQueryRequest {
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
        })
    }
}
