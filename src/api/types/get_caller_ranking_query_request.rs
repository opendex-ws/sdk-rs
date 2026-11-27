pub use crate::prelude::*;

/// Query parameters for get_caller_ranking
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetCallerRankingQueryRequest {
    /// Window the ranking statistics are measured over. Defaults to `30d`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeframe: Option<WatchlistRankingTimeframe>,
    /// Cursor from a previous page. Omit it for the first page. Each page holds 15 rows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Inclusive minimum win rate over the timeframe. Omit it for no minimum.
    #[serde(rename = "winRatePctMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub win_rate_pct_min: Option<f64>,
    /// Inclusive maximum win rate over the timeframe. Omit it for no maximum.
    #[serde(rename = "winRatePctMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub win_rate_pct_max: Option<f64>,
    /// Inclusive minimum calls over the timeframe. Sources with no calls in the timeframe are always left out.
    #[serde(rename = "totalCallsMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_calls_min: Option<i64>,
    /// Inclusive maximum calls over the timeframe. Omit it for no maximum.
    #[serde(rename = "totalCallsMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_calls_max: Option<i64>,
    /// Metric to rank by. Defaults to `performanceScore`.
    #[serde(rename = "rankBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank_by: Option<RankingRankBy>,
    /// Direction to sort the `rankBy` metric in. Defaults to `desc`.
    #[serde(rename = "orderBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<OrderBy>,
    /// Inclusive minimum overall performance score. It uses the overall score, not the timeframe score in the response.
    #[serde(rename = "performanceScoreMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub performance_score_min: Option<i64>,
    /// Inclusive maximum overall performance score. It uses the overall score, not the timeframe score in the response.
    #[serde(rename = "performanceScoreMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub performance_score_max: Option<i64>,
}

impl GetCallerRankingQueryRequest {
    pub fn builder() -> GetCallerRankingQueryRequestBuilder {
        <GetCallerRankingQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetCallerRankingQueryRequestBuilder {
    timeframe: Option<WatchlistRankingTimeframe>,
    cursor: Option<String>,
    win_rate_pct_min: Option<f64>,
    win_rate_pct_max: Option<f64>,
    total_calls_min: Option<i64>,
    total_calls_max: Option<i64>,
    rank_by: Option<RankingRankBy>,
    order_by: Option<OrderBy>,
    performance_score_min: Option<i64>,
    performance_score_max: Option<i64>,
}

impl GetCallerRankingQueryRequestBuilder {
    pub fn timeframe(mut self, value: WatchlistRankingTimeframe) -> Self {
        self.timeframe = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn win_rate_pct_min(mut self, value: f64) -> Self {
        self.win_rate_pct_min = Some(value);
        self
    }

    pub fn win_rate_pct_max(mut self, value: f64) -> Self {
        self.win_rate_pct_max = Some(value);
        self
    }

    pub fn total_calls_min(mut self, value: i64) -> Self {
        self.total_calls_min = Some(value);
        self
    }

    pub fn total_calls_max(mut self, value: i64) -> Self {
        self.total_calls_max = Some(value);
        self
    }

    pub fn rank_by(mut self, value: RankingRankBy) -> Self {
        self.rank_by = Some(value);
        self
    }

    pub fn order_by(mut self, value: OrderBy) -> Self {
        self.order_by = Some(value);
        self
    }

    pub fn performance_score_min(mut self, value: i64) -> Self {
        self.performance_score_min = Some(value);
        self
    }

    pub fn performance_score_max(mut self, value: i64) -> Self {
        self.performance_score_max = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetCallerRankingQueryRequest`].
    pub fn build(self) -> Result<GetCallerRankingQueryRequest, BuildError> {
        Ok(GetCallerRankingQueryRequest {
            timeframe: self.timeframe,
            cursor: self.cursor,
            win_rate_pct_min: self.win_rate_pct_min,
            win_rate_pct_max: self.win_rate_pct_max,
            total_calls_min: self.total_calls_min,
            total_calls_max: self.total_calls_max,
            rank_by: self.rank_by,
            order_by: self.order_by,
            performance_score_min: self.performance_score_min,
            performance_score_max: self.performance_score_max,
        })
    }
}

