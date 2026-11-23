pub use crate::prelude::*;

/// Parameters for a live view of one trader’s token PnL detail. The required `timeRange` selects the reporting window.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TraderTokenPnlDetailLivecursorParams {
    /// Window the token PnL detail covers.
    #[serde(rename = "timeRange")]
    pub time_range: TokenTimeRange,
}

impl TraderTokenPnlDetailLivecursorParams {
    pub fn builder() -> TraderTokenPnlDetailLivecursorParamsBuilder {
        <TraderTokenPnlDetailLivecursorParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderTokenPnlDetailLivecursorParamsBuilder {
    time_range: Option<TokenTimeRange>,
}

impl TraderTokenPnlDetailLivecursorParamsBuilder {
    pub fn time_range(mut self, value: TokenTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TraderTokenPnlDetailLivecursorParams`].
    /// This method will fail if any of the following fields are not set:
    /// - [`time_range`](TraderTokenPnlDetailLivecursorParamsBuilder::time_range)
    pub fn build(self) -> Result<TraderTokenPnlDetailLivecursorParams, BuildError> {
        Ok(TraderTokenPnlDetailLivecursorParams {
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
        })
    }
}
