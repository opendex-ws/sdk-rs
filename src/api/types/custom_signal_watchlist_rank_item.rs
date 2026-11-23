pub use crate::prelude::*;

/// Performance for one caller in the requested custom integration and timeframe.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CustomSignalWatchlistRankItem {
    pub automation: CustomSignalTradeAutomation,
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "averageMultiplier")]
    #[serde(with = "crate::core::number_serializers")]
    pub average_multiplier: f64,
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "highestMultiplier")]
    #[serde(with = "crate::core::number_serializers")]
    pub highest_multiplier: f64,
    /// Age in seconds at serialization time.
    #[serde(rename = "latestCallAgeSeconds")]
    pub latest_call_age_seconds: i64,
    /// Unix epoch milliseconds.
    #[serde(rename = "latestCallTimestamp")]
    pub latest_call_timestamp: i64,
    /// ISO 8601 timestamp string.
    #[serde(rename = "latestCallTimestampStr")]
    pub latest_call_timestamp_str: String,
    pub losses: i64,
    #[serde(rename = "multiplierBuckets")]
    pub multiplier_buckets: Vec<CustomSignalWatchlistRankItemMultiplierBucketsItem>,
    /// Overall performance score derived from win rate, average return, and
    /// highest return.
    #[serde(rename = "performanceScore")]
    pub performance_score: i64,
    /// Caller identity with type INTEGRATION. Its id is the caller UUID; `integrationId` is the integration UUID.
    pub source: CustomSignalCallSource,
    pub timeframe: CustomSignalWatchlistRankItemTimeframe,
    #[serde(rename = "topCall")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_call: Option<WatchlistRankTopCall>,
    #[serde(rename = "topCalls")]
    pub top_calls: Vec<WatchlistRankTopCall>,
    #[serde(rename = "totalCalls")]
    pub total_calls: i64,
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "winRatePct")]
    #[serde(with = "crate::core::number_serializers")]
    pub win_rate_pct: f64,
    pub wins: i64,
}

impl CustomSignalWatchlistRankItem {
    pub fn builder() -> CustomSignalWatchlistRankItemBuilder {
        <CustomSignalWatchlistRankItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalWatchlistRankItemBuilder {
    automation: Option<CustomSignalTradeAutomation>,
    average_multiplier: Option<f64>,
    highest_multiplier: Option<f64>,
    latest_call_age_seconds: Option<i64>,
    latest_call_timestamp: Option<i64>,
    latest_call_timestamp_str: Option<String>,
    losses: Option<i64>,
    multiplier_buckets: Option<Vec<CustomSignalWatchlistRankItemMultiplierBucketsItem>>,
    performance_score: Option<i64>,
    source: Option<CustomSignalCallSource>,
    timeframe: Option<CustomSignalWatchlistRankItemTimeframe>,
    top_call: Option<WatchlistRankTopCall>,
    top_calls: Option<Vec<WatchlistRankTopCall>>,
    total_calls: Option<i64>,
    win_rate_pct: Option<f64>,
    wins: Option<i64>,
}

impl CustomSignalWatchlistRankItemBuilder {
    pub fn automation(mut self, value: CustomSignalTradeAutomation) -> Self {
        self.automation = Some(value);
        self
    }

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
        value: Vec<CustomSignalWatchlistRankItemMultiplierBucketsItem>,
    ) -> Self {
        self.multiplier_buckets = Some(value);
        self
    }

    pub fn performance_score(mut self, value: i64) -> Self {
        self.performance_score = Some(value);
        self
    }

    pub fn source(mut self, value: CustomSignalCallSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn timeframe(mut self, value: CustomSignalWatchlistRankItemTimeframe) -> Self {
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

    /// Consumes the builder and constructs a [`CustomSignalWatchlistRankItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`automation`](CustomSignalWatchlistRankItemBuilder::automation)
    /// - [`average_multiplier`](CustomSignalWatchlistRankItemBuilder::average_multiplier)
    /// - [`highest_multiplier`](CustomSignalWatchlistRankItemBuilder::highest_multiplier)
    /// - [`latest_call_age_seconds`](CustomSignalWatchlistRankItemBuilder::latest_call_age_seconds)
    /// - [`latest_call_timestamp`](CustomSignalWatchlistRankItemBuilder::latest_call_timestamp)
    /// - [`latest_call_timestamp_str`](CustomSignalWatchlistRankItemBuilder::latest_call_timestamp_str)
    /// - [`losses`](CustomSignalWatchlistRankItemBuilder::losses)
    /// - [`multiplier_buckets`](CustomSignalWatchlistRankItemBuilder::multiplier_buckets)
    /// - [`performance_score`](CustomSignalWatchlistRankItemBuilder::performance_score)
    /// - [`source`](CustomSignalWatchlistRankItemBuilder::source)
    /// - [`timeframe`](CustomSignalWatchlistRankItemBuilder::timeframe)
    /// - [`top_calls`](CustomSignalWatchlistRankItemBuilder::top_calls)
    /// - [`total_calls`](CustomSignalWatchlistRankItemBuilder::total_calls)
    /// - [`win_rate_pct`](CustomSignalWatchlistRankItemBuilder::win_rate_pct)
    /// - [`wins`](CustomSignalWatchlistRankItemBuilder::wins)
    pub fn build(self) -> Result<CustomSignalWatchlistRankItem, BuildError> {
        Ok(CustomSignalWatchlistRankItem {
            automation: self
                .automation
                .ok_or_else(|| BuildError::missing_field("automation"))?,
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
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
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
