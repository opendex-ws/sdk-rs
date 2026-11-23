pub use crate::prelude::*;

/// Metric arrays aligned with the history timestamps.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PnlSeries {
    #[serde(rename = "activePnlUsd")]
    pub active_pnl_usd: Vec<f64>,
    #[serde(rename = "closedPnlUsd")]
    pub closed_pnl_usd: Vec<f64>,
    #[serde(rename = "totalPnlUsd")]
    pub total_pnl_usd: Vec<f64>,
}

impl PnlSeries {
    pub fn builder() -> PnlSeriesBuilder {
        <PnlSeriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PnlSeriesBuilder {
    active_pnl_usd: Option<Vec<f64>>,
    closed_pnl_usd: Option<Vec<f64>>,
    total_pnl_usd: Option<Vec<f64>>,
}

impl PnlSeriesBuilder {
    pub fn active_pnl_usd(mut self, value: Vec<f64>) -> Self {
        self.active_pnl_usd = Some(value);
        self
    }

    pub fn closed_pnl_usd(mut self, value: Vec<f64>) -> Self {
        self.closed_pnl_usd = Some(value);
        self
    }

    pub fn total_pnl_usd(mut self, value: Vec<f64>) -> Self {
        self.total_pnl_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PnlSeries`].
    /// This method will fail if any of the following fields are not set:
    /// - [`active_pnl_usd`](PnlSeriesBuilder::active_pnl_usd)
    /// - [`closed_pnl_usd`](PnlSeriesBuilder::closed_pnl_usd)
    /// - [`total_pnl_usd`](PnlSeriesBuilder::total_pnl_usd)
    pub fn build(self) -> Result<PnlSeries, BuildError> {
        Ok(PnlSeries {
            active_pnl_usd: self
                .active_pnl_usd
                .ok_or_else(|| BuildError::missing_field("active_pnl_usd"))?,
            closed_pnl_usd: self
                .closed_pnl_usd
                .ok_or_else(|| BuildError::missing_field("closed_pnl_usd"))?,
            total_pnl_usd: self
                .total_pnl_usd
                .ok_or_else(|| BuildError::missing_field("total_pnl_usd"))?,
        })
    }
}
