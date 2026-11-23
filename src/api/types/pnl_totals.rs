pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PnlTotals {
    #[serde(rename = "activePnlChgPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_pnl_chg_pct: Option<f64>,
    #[serde(rename = "activePnlUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub active_pnl_usd: f64,
    #[serde(rename = "closedPnlChgPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed_pnl_chg_pct: Option<f64>,
    #[serde(rename = "closedPnlUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub closed_pnl_usd: f64,
    #[serde(rename = "totalPnlChgPct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_pnl_chg_pct: Option<f64>,
    #[serde(rename = "totalPnlUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub total_pnl_usd: f64,
}

impl PnlTotals {
    pub fn builder() -> PnlTotalsBuilder {
        <PnlTotalsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PnlTotalsBuilder {
    active_pnl_chg_pct: Option<f64>,
    active_pnl_usd: Option<f64>,
    closed_pnl_chg_pct: Option<f64>,
    closed_pnl_usd: Option<f64>,
    total_pnl_chg_pct: Option<f64>,
    total_pnl_usd: Option<f64>,
}

impl PnlTotalsBuilder {
    pub fn active_pnl_chg_pct(mut self, value: f64) -> Self {
        self.active_pnl_chg_pct = Some(value);
        self
    }

    pub fn active_pnl_usd(mut self, value: f64) -> Self {
        self.active_pnl_usd = Some(value);
        self
    }

    pub fn closed_pnl_chg_pct(mut self, value: f64) -> Self {
        self.closed_pnl_chg_pct = Some(value);
        self
    }

    pub fn closed_pnl_usd(mut self, value: f64) -> Self {
        self.closed_pnl_usd = Some(value);
        self
    }

    pub fn total_pnl_chg_pct(mut self, value: f64) -> Self {
        self.total_pnl_chg_pct = Some(value);
        self
    }

    pub fn total_pnl_usd(mut self, value: f64) -> Self {
        self.total_pnl_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PnlTotals`].
    /// This method will fail if any of the following fields are not set:
    /// - [`active_pnl_usd`](PnlTotalsBuilder::active_pnl_usd)
    /// - [`closed_pnl_usd`](PnlTotalsBuilder::closed_pnl_usd)
    /// - [`total_pnl_usd`](PnlTotalsBuilder::total_pnl_usd)
    pub fn build(self) -> Result<PnlTotals, BuildError> {
        Ok(PnlTotals {
            active_pnl_chg_pct: self.active_pnl_chg_pct,
            active_pnl_usd: self
                .active_pnl_usd
                .ok_or_else(|| BuildError::missing_field("active_pnl_usd"))?,
            closed_pnl_chg_pct: self.closed_pnl_chg_pct,
            closed_pnl_usd: self
                .closed_pnl_usd
                .ok_or_else(|| BuildError::missing_field("closed_pnl_usd"))?,
            total_pnl_chg_pct: self.total_pnl_chg_pct,
            total_pnl_usd: self
                .total_pnl_usd
                .ok_or_else(|| BuildError::missing_field("total_pnl_usd"))?,
        })
    }
}
