pub use crate::prelude::*;

/// Query parameters for get_integration_caller_ranking
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetIntegrationCallerRankingQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeframe: Option<WatchlistRankingTimeframe>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(rename = "winRatePctMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub win_rate_pct_min: Option<f64>,
    #[serde(rename = "winRatePctMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub win_rate_pct_max: Option<f64>,
    #[serde(rename = "totalCallsMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_calls_min: Option<i64>,
    #[serde(rename = "totalCallsMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_calls_max: Option<i64>,
    #[serde(rename = "rankBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank_by: Option<RankingRankBy>,
    #[serde(rename = "orderBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<OrderBy>,
    #[serde(rename = "performanceScoreMin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub performance_score_min: Option<i64>,
    #[serde(rename = "performanceScoreMax")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub performance_score_max: Option<i64>,
}

impl GetIntegrationCallerRankingQueryRequest {
    pub fn builder() -> GetIntegrationCallerRankingQueryRequestBuilder {
        <GetIntegrationCallerRankingQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetIntegrationCallerRankingQueryRequestBuilder {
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

impl GetIntegrationCallerRankingQueryRequestBuilder {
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

    /// Consumes the builder and constructs a [`GetIntegrationCallerRankingQueryRequest`].
    pub fn build(self) -> Result<GetIntegrationCallerRankingQueryRequest, BuildError> {
        Ok(GetIntegrationCallerRankingQueryRequest {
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

