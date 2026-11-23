pub use crate::prelude::*;

/// Shared fields of WatchlistRankItem, independent of the source type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WatchlistRankItemBase {
    /// Average return multiplier across calls in the timeframe.
    #[serde(rename = "averageMultiplier")]
    #[serde(with = "crate::core::number_serializers")]
    pub average_multiplier: f64,
    /// Highest return multiplier across calls in the timeframe.
    #[serde(rename = "highestMultiplier")]
    #[serde(with = "crate::core::number_serializers")]
    pub highest_multiplier: f64,
    /// How long ago the latest call was made.
    #[serde(rename = "latestCallAgeSeconds")]
    pub latest_call_age_seconds: i64,
    /// Time of the source’s most recent tracked call, in Unix epoch milliseconds. `0` (rendered as the 1970 epoch in `latestCallTimestampStr`) is a real value: the tracking service has no dated call for the source. Treat epoch-zero as "unknown", not as a call at the epoch.
    #[serde(rename = "latestCallTimestamp")]
    pub latest_call_timestamp: i64,
    /// Time of the latest call as an ISO 8601 timestamp string.
    #[serde(rename = "latestCallTimestampStr")]
    pub latest_call_timestamp_str: String,
    /// Number of tracked calls whose since-call high stayed below 2x. Always equals the `<2x` multiplier bucket’s count.
    pub losses: i64,
    /// Complete distribution of the source’s tracked calls across fixed multiplier tiers. Win tiers (`100x` down to `2x`) count calls by the highest tier their since-call high reached; the `<2x` tier carries the losses — calls that never reached 2x. Every tier is always present (empty tiers have `count: 0`), and the tier counts sum to `totalCalls`.
    #[serde(rename = "multiplierBuckets")]
    pub multiplier_buckets: Vec<WatchlistRankItemBaseMultiplierBucketsItem>,
    /// Composite quality score from 0 through 30, computed by the price-tracking service from the source’s win rate, average return, and highest return. The exact weighting is internal; treat the score as an opaque ranking value where higher is better. Score bounds are independent of the selected timeframe.
    #[serde(rename = "performanceScore")]
    pub performance_score: i64,
    /// Window the ranking covers: `1d`, `3d`, `7d`, or `30d`.
    pub timeframe: WatchlistRankItemBaseTimeframe,
    /// Best-performing call for this source and timeframe. Do not assume it is the first entry of `topCalls`.
    #[serde(rename = "topCall")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_call: Option<WatchlistRankTopCall>,
    /// Best-performing calls, best first. At most 5.
    #[serde(rename = "topCalls")]
    pub top_calls: Vec<WatchlistRankTopCall>,
    /// Number of calls included for the source within the selected ranking timeframe.
    #[serde(rename = "totalCalls")]
    pub total_calls: i64,
    /// Share of tracked calls that count as wins, in percentage points (`42` means 42%). A call is a win when its since-call high reaches at least 2x its call-time price; every other tracked call counts as a loss. Uses the selected timeframe’s calls.
    #[serde(rename = "winRatePct")]
    #[serde(with = "crate::core::number_serializers")]
    pub win_rate_pct: f64,
    /// Number of tracked calls whose since-call high reached at least 2x. Matches the sum of the `2x` and higher multiplier buckets.
    pub wins: i64,
}

impl WatchlistRankItemBase {
    pub fn builder() -> WatchlistRankItemBaseBuilder {
        <WatchlistRankItemBaseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistRankItemBaseBuilder {
    average_multiplier: Option<f64>,
    highest_multiplier: Option<f64>,
    latest_call_age_seconds: Option<i64>,
    latest_call_timestamp: Option<i64>,
    latest_call_timestamp_str: Option<String>,
    losses: Option<i64>,
    multiplier_buckets: Option<Vec<WatchlistRankItemBaseMultiplierBucketsItem>>,
    performance_score: Option<i64>,
    timeframe: Option<WatchlistRankItemBaseTimeframe>,
    top_call: Option<WatchlistRankTopCall>,
    top_calls: Option<Vec<WatchlistRankTopCall>>,
    total_calls: Option<i64>,
    win_rate_pct: Option<f64>,
    wins: Option<i64>,
}

impl WatchlistRankItemBaseBuilder {
    pub fn average_multiplier(mut self, value: f64) -> Self {
        self.average_multiplier = Some(value);
        self
    }

    pub fn highest_multiplier(mut self, value: f64) -> Self {
        self.highest_multiplier = Some(value);
        self
    }

    pub fn latest_call_age_seconds(mut self, value: i64) -> Self {
        self.latest_call_age_seconds = Some(value);
        self
    }

    pub fn latest_call_timestamp(mut self, value: i64) -> Self {
        self.latest_call_timestamp = Some(value);
        self
    }

    pub fn latest_call_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.latest_call_timestamp_str = Some(value.into());
        self
    }

    pub fn losses(mut self, value: i64) -> Self {
        self.losses = Some(value);
        self
    }

    pub fn multiplier_buckets(
        mut self,
        value: Vec<WatchlistRankItemBaseMultiplierBucketsItem>,
    ) -> Self {
        self.multiplier_buckets = Some(value);
        self
    }

    pub fn performance_score(mut self, value: i64) -> Self {
        self.performance_score = Some(value);
        self
    }

    pub fn timeframe(mut self, value: WatchlistRankItemBaseTimeframe) -> Self {
        self.timeframe = Some(value);
        self
    }

    pub fn top_call(mut self, value: WatchlistRankTopCall) -> Self {
        self.top_call = Some(value);
        self
    }

    pub fn top_calls(mut self, value: Vec<WatchlistRankTopCall>) -> Self {
        self.top_calls = Some(value);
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

    /// Consumes the builder and constructs a [`WatchlistRankItemBase`].
    /// This method will fail if any of the following fields are not set:
    /// - [`average_multiplier`](WatchlistRankItemBaseBuilder::average_multiplier)
    /// - [`highest_multiplier`](WatchlistRankItemBaseBuilder::highest_multiplier)
    /// - [`latest_call_age_seconds`](WatchlistRankItemBaseBuilder::latest_call_age_seconds)
    /// - [`latest_call_timestamp`](WatchlistRankItemBaseBuilder::latest_call_timestamp)
    /// - [`latest_call_timestamp_str`](WatchlistRankItemBaseBuilder::latest_call_timestamp_str)
    /// - [`losses`](WatchlistRankItemBaseBuilder::losses)
    /// - [`multiplier_buckets`](WatchlistRankItemBaseBuilder::multiplier_buckets)
    /// - [`performance_score`](WatchlistRankItemBaseBuilder::performance_score)
    /// - [`timeframe`](WatchlistRankItemBaseBuilder::timeframe)
    /// - [`top_calls`](WatchlistRankItemBaseBuilder::top_calls)
    /// - [`total_calls`](WatchlistRankItemBaseBuilder::total_calls)
    /// - [`win_rate_pct`](WatchlistRankItemBaseBuilder::win_rate_pct)
    /// - [`wins`](WatchlistRankItemBaseBuilder::wins)
    pub fn build(self) -> Result<WatchlistRankItemBase, BuildError> {
        Ok(WatchlistRankItemBase {
            average_multiplier: self
                .average_multiplier
                .ok_or_else(|| BuildError::missing_field("average_multiplier"))?,
            highest_multiplier: self
                .highest_multiplier
                .ok_or_else(|| BuildError::missing_field("highest_multiplier"))?,
            latest_call_age_seconds: self
                .latest_call_age_seconds
                .ok_or_else(|| BuildError::missing_field("latest_call_age_seconds"))?,
            latest_call_timestamp: self
                .latest_call_timestamp
                .ok_or_else(|| BuildError::missing_field("latest_call_timestamp"))?,
            latest_call_timestamp_str: self
                .latest_call_timestamp_str
                .ok_or_else(|| BuildError::missing_field("latest_call_timestamp_str"))?,
            losses: self
                .losses
                .ok_or_else(|| BuildError::missing_field("losses"))?,
            multiplier_buckets: self
                .multiplier_buckets
                .ok_or_else(|| BuildError::missing_field("multiplier_buckets"))?,
            performance_score: self
                .performance_score
                .ok_or_else(|| BuildError::missing_field("performance_score"))?,
            timeframe: self
                .timeframe
                .ok_or_else(|| BuildError::missing_field("timeframe"))?,
            top_call: self.top_call,
            top_calls: self
                .top_calls
                .ok_or_else(|| BuildError::missing_field("top_calls"))?,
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
