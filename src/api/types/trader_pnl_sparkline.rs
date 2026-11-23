pub use crate::prelude::*;

/// A trader's cumulative PnL time series in US dollars, sampled at regular UTC-day intervals.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TraderPnlSparkline {
    /// Seconds between values in `pnlUsd`. Always 86400, one UTC day.
    #[serde(rename = "intervalSeconds")]
    pub interval_seconds: i64,
    /// Cumulative PnL in USD, one value per `intervalSeconds` from `startsAtTimestamp`. A day with no activity repeats the previous value.
    #[serde(rename = "pnlUsd")]
    pub pnl_usd: Vec<f64>,
    /// When the first value in `pnlUsd` starts.
    #[serde(rename = "startsAtTimestamp")]
    pub starts_at_timestamp: i64,
    /// ISO 8601 string for `startsAtTimestamp`.
    #[serde(rename = "startsAtTimestampStr")]
    pub starts_at_timestamp_str: String,
}

impl TraderPnlSparkline {
    pub fn builder() -> TraderPnlSparklineBuilder {
        <TraderPnlSparklineBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderPnlSparklineBuilder {
    interval_seconds: Option<i64>,
    pnl_usd: Option<Vec<f64>>,
    starts_at_timestamp: Option<i64>,
    starts_at_timestamp_str: Option<String>,
}

impl TraderPnlSparklineBuilder {
    pub fn interval_seconds(mut self, value: i64) -> Self {
        self.interval_seconds = Some(value);
        self
    }

    pub fn pnl_usd(mut self, value: Vec<f64>) -> Self {
        self.pnl_usd = Some(value);
        self
    }

    pub fn starts_at_timestamp(mut self, value: i64) -> Self {
        self.starts_at_timestamp = Some(value);
        self
    }

    pub fn starts_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.starts_at_timestamp_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TraderPnlSparkline`].
    /// This method will fail if any of the following fields are not set:
    /// - [`interval_seconds`](TraderPnlSparklineBuilder::interval_seconds)
    /// - [`pnl_usd`](TraderPnlSparklineBuilder::pnl_usd)
    /// - [`starts_at_timestamp`](TraderPnlSparklineBuilder::starts_at_timestamp)
    /// - [`starts_at_timestamp_str`](TraderPnlSparklineBuilder::starts_at_timestamp_str)
    pub fn build(self) -> Result<TraderPnlSparkline, BuildError> {
        Ok(TraderPnlSparkline {
            interval_seconds: self
                .interval_seconds
                .ok_or_else(|| BuildError::missing_field("interval_seconds"))?,
            pnl_usd: self
                .pnl_usd
                .ok_or_else(|| BuildError::missing_field("pnl_usd"))?,
            starts_at_timestamp: self
                .starts_at_timestamp
                .ok_or_else(|| BuildError::missing_field("starts_at_timestamp"))?,
            starts_at_timestamp_str: self
                .starts_at_timestamp_str
                .ok_or_else(|| BuildError::missing_field("starts_at_timestamp_str"))?,
        })
    }
}
