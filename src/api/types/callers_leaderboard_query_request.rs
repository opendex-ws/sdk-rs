pub use crate::prelude::*;

/// Query parameters for callers_leaderboard
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CallersLeaderboardQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    pub filter: LeaderboardFilter,
    #[serde(default)]
    pub sources: Vec<Option<CallerSource>>,
    #[serde(rename = "sortBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_by: Option<LeaderboardSortBy>,
    #[serde(rename = "sortDesc")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_desc: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeframe: Option<LeaderboardTimeframe>,
    #[serde(rename = "minWinrate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min_winrate: Option<f64>,
    #[serde(rename = "maxWinrate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max_winrate: Option<f64>,
    #[serde(rename = "minCalls")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_calls: Option<i64>,
    #[serde(rename = "maxCalls")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_calls: Option<i64>,
    #[serde(rename = "minPerformanceScore")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_performance_score: Option<i64>,
    #[serde(rename = "maxPerformanceScore")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_performance_score: Option<i64>,
    /// When `true`, returns only built-in callers regardless of authentication (`builtinOnly` in the API).
    /// This lets authenticated users access the same global leaderboard that unauthenticated users see.
    /// When `false` or omitted, authenticated users see their own callers (Telegram connections, user lists, copytrade wallets, etc.).
    /// Unauthenticated requests always return built-in callers regardless of this flag.
    #[serde(rename = "builtinOnly")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub builtin_only: Option<bool>,
}

impl CallersLeaderboardQueryRequest {
    pub fn builder() -> CallersLeaderboardQueryRequestBuilder {
        <CallersLeaderboardQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CallersLeaderboardQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
    filter: Option<LeaderboardFilter>,
    sources: Option<Vec<Option<CallerSource>>>,
    sort_by: Option<LeaderboardSortBy>,
    sort_desc: Option<bool>,
    timeframe: Option<LeaderboardTimeframe>,
    min_winrate: Option<f64>,
    max_winrate: Option<f64>,
    min_calls: Option<i64>,
    max_calls: Option<i64>,
    min_performance_score: Option<i64>,
    max_performance_score: Option<i64>,
    builtin_only: Option<bool>,
}

impl CallersLeaderboardQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn filter(mut self, value: LeaderboardFilter) -> Self {
        self.filter = Some(value);
        self
    }

    pub fn sources(mut self, value: Vec<Option<CallerSource>>) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn sort_by(mut self, value: LeaderboardSortBy) -> Self {
        self.sort_by = Some(value);
        self
    }

    pub fn sort_desc(mut self, value: bool) -> Self {
        self.sort_desc = Some(value);
        self
    }

    pub fn timeframe(mut self, value: LeaderboardTimeframe) -> Self {
        self.timeframe = Some(value);
        self
    }

    pub fn min_winrate(mut self, value: f64) -> Self {
        self.min_winrate = Some(value);
        self
    }

    pub fn max_winrate(mut self, value: f64) -> Self {
        self.max_winrate = Some(value);
        self
    }

    pub fn min_calls(mut self, value: i64) -> Self {
        self.min_calls = Some(value);
        self
    }

    pub fn max_calls(mut self, value: i64) -> Self {
        self.max_calls = Some(value);
        self
    }

    pub fn min_performance_score(mut self, value: i64) -> Self {
        self.min_performance_score = Some(value);
        self
    }

    pub fn max_performance_score(mut self, value: i64) -> Self {
        self.max_performance_score = Some(value);
        self
    }

    pub fn builtin_only(mut self, value: bool) -> Self {
        self.builtin_only = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CallersLeaderboardQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`filter`](CallersLeaderboardQueryRequestBuilder::filter)
    /// - [`sources`](CallersLeaderboardQueryRequestBuilder::sources)
    pub fn build(self) -> Result<CallersLeaderboardQueryRequest, BuildError> {
        Ok(CallersLeaderboardQueryRequest {
            page: self.page,
            limit: self.limit,
            filter: self
                .filter
                .ok_or_else(|| BuildError::missing_field("filter"))?,
            sources: self
                .sources
                .ok_or_else(|| BuildError::missing_field("sources"))?,
            sort_by: self.sort_by,
            sort_desc: self.sort_desc,
            timeframe: self.timeframe,
            min_winrate: self.min_winrate,
            max_winrate: self.max_winrate,
            min_calls: self.min_calls,
            max_calls: self.max_calls,
            min_performance_score: self.min_performance_score,
            max_performance_score: self.max_performance_score,
            builtin_only: self.builtin_only,
        })
    }
}
