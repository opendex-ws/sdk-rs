pub use crate::prelude::*;

/// Query parameters for traders_overview
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradersOverviewQueryRequest {
    /// Window the analytics are measured over.
    #[serde(rename = "timeRange")]
    pub time_range: WalletTimeRange,
}

impl TradersOverviewQueryRequest {
    pub fn builder() -> TradersOverviewQueryRequestBuilder {
        <TradersOverviewQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradersOverviewQueryRequestBuilder {
    time_range: Option<WalletTimeRange>,
}

impl TradersOverviewQueryRequestBuilder {
    pub fn time_range(mut self, value: WalletTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradersOverviewQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`time_range`](TradersOverviewQueryRequestBuilder::time_range)
    pub fn build(self) -> Result<TradersOverviewQueryRequest, BuildError> {
        Ok(TradersOverviewQueryRequest {
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
        })
    }
}
