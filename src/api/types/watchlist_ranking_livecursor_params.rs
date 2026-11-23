pub use crate::prelude::*;

/// Optional parameters for a live watchlist-ranking subscription, including cursor boundaries, the ranking window, sort direction, ranking metric, and metric filters.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistRankingLivecursorParams {
    /// End of the window. Omit it to start at the beginning. Required when `startCursor` is set.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Sort direction: `asc` for ascending or `desc` for descending.
    #[serde(rename = "orderBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<OrderBy>,
    /// Highest performance score to include, from 0 to 30. Scored independently of `timeframe`, so the returned score may differ.
    #[serde(rename = "performanceScoreMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub performance_score_max: Option<i64>,
    /// Lowest performance score to include, from 0 to 30. Scored independently of `timeframe`, so the returned score may differ.
    #[serde(rename = "performanceScoreMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub performance_score_min: Option<i64>,
    /// Ranking metric: `performanceScore`, `winRatePct`, `totalCalls`, `averageMultiplier`, or `highestMultiplier`.
    #[serde(rename = "rankBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank_by: Option<RankingRankBy>,
    /// Start of the window. Omit it for a live subscription; setting it selects a fixed window and requires `endCursor` too.
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
    /// Ranking window: `1d`, `3d`, `7d`, or `30d`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeframe: Option<WatchlistRankingTimeframe>,
    /// Most calls in the timeframe to include. Sources with no calls in the timeframe are always excluded.
    #[serde(rename = "totalCallsMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_calls_max: Option<i64>,
    /// Fewest calls in the timeframe to include. Sources with no calls in the timeframe are always excluded.
    #[serde(rename = "totalCallsMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_calls_min: Option<i64>,
    /// Highest win rate to include, from 0 to 100.
    #[serde(rename = "winRatePctMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub win_rate_pct_max: Option<f64>,
    /// Lowest win rate to include, from 0 to 100.
    #[serde(rename = "winRatePctMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub win_rate_pct_min: Option<f64>,
}

impl WatchlistRankingLivecursorParams {
    pub fn builder() -> WatchlistRankingLivecursorParamsBuilder {
        <WatchlistRankingLivecursorParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistRankingLivecursorParamsBuilder {
    end_cursor: Option<String>,
    order_by: Option<OrderBy>,
    performance_score_max: Option<i64>,
    performance_score_min: Option<i64>,
    rank_by: Option<RankingRankBy>,
    start_cursor: Option<String>,
    timeframe: Option<WatchlistRankingTimeframe>,
    total_calls_max: Option<i64>,
    total_calls_min: Option<i64>,
    win_rate_pct_max: Option<f64>,
    win_rate_pct_min: Option<f64>,
}

impl WatchlistRankingLivecursorParamsBuilder {
    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn order_by(mut self, value: OrderBy) -> Self {
        self.order_by = Some(value);
        self
    }

    pub fn performance_score_max(mut self, value: i64) -> Self {
        self.performance_score_max = Some(value);
        self
    }

    pub fn performance_score_min(mut self, value: i64) -> Self {
        self.performance_score_min = Some(value);
        self
    }

    pub fn rank_by(mut self, value: RankingRankBy) -> Self {
        self.rank_by = Some(value);
        self
    }

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    pub fn timeframe(mut self, value: WatchlistRankingTimeframe) -> Self {
        self.timeframe = Some(value);
        self
    }

    pub fn total_calls_max(mut self, value: i64) -> Self {
        self.total_calls_max = Some(value);
        self
    }

    pub fn total_calls_min(mut self, value: i64) -> Self {
        self.total_calls_min = Some(value);
        self
    }

    pub fn win_rate_pct_max(mut self, value: f64) -> Self {
        self.win_rate_pct_max = Some(value);
        self
    }

    pub fn win_rate_pct_min(mut self, value: f64) -> Self {
        self.win_rate_pct_min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistRankingLivecursorParams`].
    pub fn build(self) -> Result<WatchlistRankingLivecursorParams, BuildError> {
        Ok(WatchlistRankingLivecursorParams {
            end_cursor: self.end_cursor,
            order_by: self.order_by,
            performance_score_max: self.performance_score_max,
            performance_score_min: self.performance_score_min,
            rank_by: self.rank_by,
            start_cursor: self.start_cursor,
            timeframe: self.timeframe,
            total_calls_max: self.total_calls_max,
            total_calls_min: self.total_calls_min,
            win_rate_pct_max: self.win_rate_pct_max,
            win_rate_pct_min: self.win_rate_pct_min,
        })
    }
}
