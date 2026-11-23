pub use crate::prelude::*;

/// Overview of a trader for a selected time range, including wallet and chain identity, recent swap timing, optional wallet balance, period statistics, and a PnL sparkline.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TraderOverview {
    #[serde(flatten)]
    pub trader_snapshot_base_fields: TraderSnapshotBase,
    /// Daily cumulative PnL in USD over the last 90 UTC days, whatever `timeRange` is set to.
    #[serde(rename = "pnlSparkline")]
    pub pnl_sparkline: TraderPnlSparkline,
    /// PnL, volume, fees, trade counts, and win rate over the selected `timeRange`.
    pub stats: TraderPnlStats,
    /// Window the `stats` cover. `pnlSparkline` always covers the last 90 days regardless.
    #[serde(rename = "timeRange")]
    pub time_range: TraderOverviewTimeRange,
}

impl TraderOverview {
    pub fn builder() -> TraderOverviewBuilder {
        <TraderOverviewBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderOverviewBuilder {
    trader_snapshot_base_fields: Option<TraderSnapshotBase>,
    pnl_sparkline: Option<TraderPnlSparkline>,
    stats: Option<TraderPnlStats>,
    time_range: Option<TraderOverviewTimeRange>,
}

impl TraderOverviewBuilder {
    pub fn trader_snapshot_base_fields(mut self, value: TraderSnapshotBase) -> Self {
        self.trader_snapshot_base_fields = Some(value);
        self
    }

    pub fn pnl_sparkline(mut self, value: TraderPnlSparkline) -> Self {
        self.pnl_sparkline = Some(value);
        self
    }

    pub fn stats(mut self, value: TraderPnlStats) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn time_range(mut self, value: TraderOverviewTimeRange) -> Self {
        self.time_range = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TraderOverview`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trader_snapshot_base_fields`](TraderOverviewBuilder::trader_snapshot_base_fields)
    /// - [`pnl_sparkline`](TraderOverviewBuilder::pnl_sparkline)
    /// - [`stats`](TraderOverviewBuilder::stats)
    /// - [`time_range`](TraderOverviewBuilder::time_range)
    pub fn build(self) -> Result<TraderOverview, BuildError> {
        Ok(TraderOverview {
            trader_snapshot_base_fields: self
                .trader_snapshot_base_fields
                .ok_or_else(|| BuildError::missing_field("trader_snapshot_base_fields"))?,
            pnl_sparkline: self
                .pnl_sparkline
                .ok_or_else(|| BuildError::missing_field("pnl_sparkline"))?,
            stats: self
                .stats
                .ok_or_else(|| BuildError::missing_field("stats"))?,
            time_range: self
                .time_range
                .ok_or_else(|| BuildError::missing_field("time_range"))?,
        })
    }
}
