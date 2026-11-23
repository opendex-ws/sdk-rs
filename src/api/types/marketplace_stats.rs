pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MarketplaceStats {
    /// Unix epoch milliseconds.
    #[serde(rename = "calculatedAtTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculated_at_timestamp: Option<i64>,
    /// ISO 8601 timestamp string.
    #[serde(rename = "calculatedAtTimestampStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculated_at_timestamp_str: Option<String>,
    /// rounded plain number token for this decimal field.
    #[serde(rename = "creatorWageredUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub creator_wagered_usd: Option<f64>,
    /// Exact unrounded plain decimal string for this decimal field.
    #[serde(rename = "creatorWageredUsdStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_wagered_usd_str: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<WatchlistRankingMetrics>,
    pub state: MarketplaceMetricState,
    #[serde(rename = "stopOut")]
    pub stop_out: MarketplaceStopOut,
    /// rounded plain number token for this decimal field.
    #[serde(rename = "totalVolumeUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total_volume_usd: Option<f64>,
    /// Exact unrounded plain decimal string for this decimal field.
    #[serde(rename = "totalVolumeUsdStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_volume_usd_str: Option<String>,
    /// Distinct users with an active subscription bot.
    pub users: i64,
    #[serde(rename = "volumeChart")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume_chart: Option<Vec<MarketplaceVolumePoint>>,
}

impl MarketplaceStats {
    pub fn builder() -> MarketplaceStatsBuilder {
        <MarketplaceStatsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplaceStatsBuilder {
    calculated_at_timestamp: Option<i64>,
    calculated_at_timestamp_str: Option<String>,
    creator_wagered_usd: Option<f64>,
    creator_wagered_usd_str: Option<String>,
    metrics: Option<WatchlistRankingMetrics>,
    state: Option<MarketplaceMetricState>,
    stop_out: Option<MarketplaceStopOut>,
    total_volume_usd: Option<f64>,
    total_volume_usd_str: Option<String>,
    users: Option<i64>,
    volume_chart: Option<Vec<MarketplaceVolumePoint>>,
}

impl MarketplaceStatsBuilder {
    pub fn calculated_at_timestamp(mut self, value: i64) -> Self {
        self.calculated_at_timestamp = Some(value);
        self
    }

    pub fn calculated_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.calculated_at_timestamp_str = Some(value.into());
        self
    }

    pub fn creator_wagered_usd(mut self, value: f64) -> Self {
        self.creator_wagered_usd = Some(value);
        self
    }

    pub fn creator_wagered_usd_str(mut self, value: impl Into<String>) -> Self {
        self.creator_wagered_usd_str = Some(value.into());
        self
    }

    pub fn metrics(mut self, value: WatchlistRankingMetrics) -> Self {
        self.metrics = Some(value);
        self
    }

    pub fn state(mut self, value: MarketplaceMetricState) -> Self {
        self.state = Some(value);
        self
    }

    pub fn stop_out(mut self, value: MarketplaceStopOut) -> Self {
        self.stop_out = Some(value);
        self
    }

    pub fn total_volume_usd(mut self, value: f64) -> Self {
        self.total_volume_usd = Some(value);
        self
    }

    pub fn total_volume_usd_str(mut self, value: impl Into<String>) -> Self {
        self.total_volume_usd_str = Some(value.into());
        self
    }

    pub fn users(mut self, value: i64) -> Self {
        self.users = Some(value);
        self
    }

    pub fn volume_chart(mut self, value: Vec<MarketplaceVolumePoint>) -> Self {
        self.volume_chart = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketplaceStats`].
    /// This method will fail if any of the following fields are not set:
    /// - [`state`](MarketplaceStatsBuilder::state)
    /// - [`stop_out`](MarketplaceStatsBuilder::stop_out)
    /// - [`users`](MarketplaceStatsBuilder::users)
    pub fn build(self) -> Result<MarketplaceStats, BuildError> {
        Ok(MarketplaceStats {
            calculated_at_timestamp: self.calculated_at_timestamp,
            calculated_at_timestamp_str: self.calculated_at_timestamp_str,
            creator_wagered_usd: self.creator_wagered_usd,
            creator_wagered_usd_str: self.creator_wagered_usd_str,
            metrics: self.metrics,
            state: self
                .state
                .ok_or_else(|| BuildError::missing_field("state"))?,
            stop_out: self
                .stop_out
                .ok_or_else(|| BuildError::missing_field("stop_out"))?,
            total_volume_usd: self.total_volume_usd,
            total_volume_usd_str: self.total_volume_usd_str,
            users: self
                .users
                .ok_or_else(|| BuildError::missing_field("users"))?,
            volume_chart: self.volume_chart,
        })
    }
}
