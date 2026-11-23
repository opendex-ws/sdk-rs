pub use crate::prelude::*;

/// Query parameters for traders_token_pnl
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradersTokenPnlQueryRequest {
    /// Window the PnL is measured over.
    #[serde(rename = "timeRange")]
    pub time_range: TokenTimeRange,
}

impl TradersTokenPnlQueryRequest {
    pub fn builder() -> TradersTokenPnlQueryRequestBuilder {
        <TradersTokenPnlQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradersTokenPnlQueryRequestBuilder {
    time_range: Option<TokenTimeRange>,
}

impl TradersTokenPnlQueryRequestBuilder {
    pub fn time_range(mut self, value: TokenTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradersTokenPnlQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`time_range`](TradersTokenPnlQueryRequestBuilder::time_range)
    pub fn build(self) -> Result<TradersTokenPnlQueryRequest, BuildError> {
        Ok(TradersTokenPnlQueryRequest {
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
        })
    }
}
