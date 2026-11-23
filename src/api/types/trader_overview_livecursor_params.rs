pub use crate::prelude::*;

/// Parameters for requesting trader overview data for a selected time range. The `timeRange` value is required.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TraderOverviewLivecursorParams {
    /// Window the overview covers.
    #[serde(rename = "timeRange")]
    pub time_range: WalletTimeRange,
}

impl TraderOverviewLivecursorParams {
    pub fn builder() -> TraderOverviewLivecursorParamsBuilder {
        <TraderOverviewLivecursorParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderOverviewLivecursorParamsBuilder {
    time_range: Option<WalletTimeRange>,
}

impl TraderOverviewLivecursorParamsBuilder {
    pub fn time_range(mut self, value: WalletTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TraderOverviewLivecursorParams`].
    /// This method will fail if any of the following fields are not set:
    /// - [`time_range`](TraderOverviewLivecursorParamsBuilder::time_range)
    pub fn build(self) -> Result<TraderOverviewLivecursorParams, BuildError> {
        Ok(TraderOverviewLivecursorParams {
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
        })
    }
}
