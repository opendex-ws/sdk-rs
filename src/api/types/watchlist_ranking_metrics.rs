pub use crate::prelude::*;

/// Aggregate caller performance for the selected reporting window.
/// Shared by ranking and marketplace without source or automation metadata.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistRankingMetrics {
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "averageMultiplier")]
    #[serde(with = "crate::core::number_serializers")]
    pub average_multiplier: f64,
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "highestMultiplier")]
    #[serde(with = "crate::core::number_serializers")]
    pub highest_multiplier: f64,
    pub losses: i64,
    /// Overall performance score derived from win rate, average return, and
    /// highest return.
    #[serde(rename = "performanceScore")]
    pub performance_score: i64,
    #[serde(rename = "totalCalls")]
    pub total_calls: i64,
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "winRatePct")]
    #[serde(with = "crate::core::number_serializers")]
    pub win_rate_pct: f64,
    pub wins: i64,
}

impl WatchlistRankingMetrics {
    pub fn builder() -> WatchlistRankingMetricsBuilder {
        <WatchlistRankingMetricsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistRankingMetricsBuilder {
    average_multiplier: Option<f64>,
    highest_multiplier: Option<f64>,
    losses: Option<i64>,
    performance_score: Option<i64>,
    total_calls: Option<i64>,
    win_rate_pct: Option<f64>,
    wins: Option<i64>,
}

impl WatchlistRankingMetricsBuilder {
    pub fn average_multiplier(mut self, value: f64) -> Self {
        self.average_multiplier = Some(value);
        self
    }

    pub fn highest_multiplier(mut self, value: f64) -> Self {
        self.highest_multiplier = Some(value);
        self
    }

    pub fn losses(mut self, value: i64) -> Self {
        self.losses = Some(value);
        self
    }

    pub fn performance_score(mut self, value: i64) -> Self {
        self.performance_score = Some(value);
        self
    }

    pub fn total_calls(mut self, value: i64) -> Self {
        self.total_calls = Some(value);
        self
    }

    pub fn win_rate_pct(mut self, value: f64) -> Self {
        self.win_rate_pct = Some(value);
        self
    }

    pub fn wins(mut self, value: i64) -> Self {
        self.wins = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistRankingMetrics`].
    /// This method will fail if any of the following fields are not set:
    /// - [`average_multiplier`](WatchlistRankingMetricsBuilder::average_multiplier)
    /// - [`highest_multiplier`](WatchlistRankingMetricsBuilder::highest_multiplier)
    /// - [`losses`](WatchlistRankingMetricsBuilder::losses)
    /// - [`performance_score`](WatchlistRankingMetricsBuilder::performance_score)
    /// - [`total_calls`](WatchlistRankingMetricsBuilder::total_calls)
    /// - [`win_rate_pct`](WatchlistRankingMetricsBuilder::win_rate_pct)
    /// - [`wins`](WatchlistRankingMetricsBuilder::wins)
    pub fn build(self) -> Result<WatchlistRankingMetrics, BuildError> {
        Ok(WatchlistRankingMetrics {
            average_multiplier: self
                .average_multiplier
                .ok_or_else(|| BuildError::missing_field("average_multiplier"))?,
            highest_multiplier: self
                .highest_multiplier
                .ok_or_else(|| BuildError::missing_field("highest_multiplier"))?,
            losses: self
                .losses
                .ok_or_else(|| BuildError::missing_field("losses"))?,
            performance_score: self
                .performance_score
                .ok_or_else(|| BuildError::missing_field("performance_score"))?,
            total_calls: self
                .total_calls
                .ok_or_else(|| BuildError::missing_field("total_calls"))?,
            win_rate_pct: self
                .win_rate_pct
                .ok_or_else(|| BuildError::missing_field("win_rate_pct"))?,
            wins: self.wins.ok_or_else(|| BuildError::missing_field("wins"))?,
        })
    }
}
