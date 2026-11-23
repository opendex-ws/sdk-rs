pub use crate::prelude::*;

/// Query parameters for ranking endpoints. `timeframe` defaults to `30d`; omit `cursor` or send an empty value to request the first page.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistRankingQuery {
    /// Page to fetch. Omit it for the first page, then send the returned next cursor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Sort direction for the selected ranking field: `asc` for lowest to highest or `desc` for highest to lowest. Defaults to `desc` when omitted.
    #[serde(rename = "orderBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<OrderBy>,
    /// Highest performance score to include. Omit it for no upper bound.
    #[serde(rename = "performanceScoreMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub performance_score_max: Option<i64>,
    /// Lowest performance score to include. Omit it for no lower bound.
    #[serde(rename = "performanceScoreMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub performance_score_min: Option<i64>,
    /// Ranking field: `performanceScore`, `winRatePct`, `totalCalls`, `averageMultiplier`, or `highestMultiplier`.
    #[serde(rename = "rankBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank_by: Option<RankingRankBy>,
    /// Time window used to calculate rankings. Omitted values default to `30d`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeframe: Option<WatchlistRankingTimeframe>,
    /// Most calls to include. Omit it for no upper bound.
    #[serde(rename = "totalCallsMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_calls_max: Option<i64>,
    /// Fewest calls to include. Omit it for no lower bound.
    #[serde(rename = "totalCallsMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_calls_min: Option<i64>,
    /// Highest win rate to include. Omit it for no upper bound.
    #[serde(rename = "winRatePctMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub win_rate_pct_max: Option<f64>,
    /// Lowest win rate to include. Omit it for no lower bound.
    #[serde(rename = "winRatePctMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub win_rate_pct_min: Option<f64>,
}

impl WatchlistRankingQuery {
    pub fn builder() -> WatchlistRankingQueryBuilder {
        <WatchlistRankingQueryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistRankingQueryBuilder {
    cursor: Option<String>,
    order_by: Option<OrderBy>,
    performance_score_max: Option<i64>,
    performance_score_min: Option<i64>,
    rank_by: Option<RankingRankBy>,
    timeframe: Option<WatchlistRankingTimeframe>,
    total_calls_max: Option<i64>,
    total_calls_min: Option<i64>,
    win_rate_pct_max: Option<f64>,
    win_rate_pct_min: Option<f64>,
}

impl WatchlistRankingQueryBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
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

    /// Consumes the builder and constructs a [`WatchlistRankingQuery`].
    pub fn build(self) -> Result<WatchlistRankingQuery, BuildError> {
        Ok(WatchlistRankingQuery {
            cursor: self.cursor,
            order_by: self.order_by,
            performance_score_max: self.performance_score_max,
            performance_score_min: self.performance_score_min,
            rank_by: self.rank_by,
            timeframe: self.timeframe,
            total_calls_max: self.total_calls_max,
            total_calls_min: self.total_calls_min,
            win_rate_pct_max: self.win_rate_pct_max,
            win_rate_pct_min: self.win_rate_pct_min,
        })
    }
}
