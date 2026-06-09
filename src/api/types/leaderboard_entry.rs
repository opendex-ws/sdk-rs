pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LeaderboardEntry {
    #[serde(rename = "averageReturn")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub average_return: f64,
    #[serde(rename = "callerId")]
    #[serde(default)]
    pub caller_id: String,
    #[serde(rename = "highestReturn")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub highest_return: f64,
    #[serde(rename = "latestCallAt")]
    #[serde(default)]
    pub latest_call_at: i64,
    #[serde(default)]
    pub losses: i64,
    #[serde(default)]
    pub name: String,
    #[serde(rename = "performanceScore")]
    #[serde(default)]
    pub performance_score: i64,
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    pub source: CallerSource,
    #[serde(rename = "topCall")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_call: Option<LeaderboardTopCall>,
    #[serde(rename = "topCalls")]
    #[serde(default)]
    pub top_calls: Vec<LeaderboardTopCall>,
    #[serde(rename = "totalCalls")]
    #[serde(default)]
    pub total_calls: i64,
    #[serde(rename = "winBuckets")]
    #[serde(default)]
    pub win_buckets: Vec<LeaderboardWinBucket>,
    #[serde(rename = "winRate")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub win_rate: f64,
    #[serde(default)]
    pub wins: i64,
}

impl LeaderboardEntry {
    pub fn builder() -> LeaderboardEntryBuilder {
        <LeaderboardEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LeaderboardEntryBuilder {
    average_return: Option<f64>,
    caller_id: Option<String>,
    highest_return: Option<f64>,
    latest_call_at: Option<i64>,
    losses: Option<i64>,
    name: Option<String>,
    performance_score: Option<i64>,
    photo_id: Option<String>,
    source: Option<CallerSource>,
    top_call: Option<LeaderboardTopCall>,
    top_calls: Option<Vec<LeaderboardTopCall>>,
    total_calls: Option<i64>,
    win_buckets: Option<Vec<LeaderboardWinBucket>>,
    win_rate: Option<f64>,
    wins: Option<i64>,
}

impl LeaderboardEntryBuilder {
    pub fn average_return(mut self, value: f64) -> Self {
        self.average_return = Some(value);
        self
    }

    pub fn caller_id(mut self, value: impl Into<String>) -> Self {
        self.caller_id = Some(value.into());
        self
    }

    pub fn highest_return(mut self, value: f64) -> Self {
        self.highest_return = Some(value);
        self
    }

    pub fn latest_call_at(mut self, value: i64) -> Self {
        self.latest_call_at = Some(value);
        self
    }

    pub fn losses(mut self, value: i64) -> Self {
        self.losses = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn performance_score(mut self, value: i64) -> Self {
        self.performance_score = Some(value);
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    pub fn source(mut self, value: CallerSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn top_call(mut self, value: LeaderboardTopCall) -> Self {
        self.top_call = Some(value);
        self
    }

    pub fn top_calls(mut self, value: Vec<LeaderboardTopCall>) -> Self {
        self.top_calls = Some(value);
        self
    }

    pub fn total_calls(mut self, value: i64) -> Self {
        self.total_calls = Some(value);
        self
    }

    pub fn win_buckets(mut self, value: Vec<LeaderboardWinBucket>) -> Self {
        self.win_buckets = Some(value);
        self
    }

    pub fn win_rate(mut self, value: f64) -> Self {
        self.win_rate = Some(value);
        self
    }

    pub fn wins(mut self, value: i64) -> Self {
        self.wins = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LeaderboardEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`average_return`](LeaderboardEntryBuilder::average_return)
    /// - [`caller_id`](LeaderboardEntryBuilder::caller_id)
    /// - [`highest_return`](LeaderboardEntryBuilder::highest_return)
    /// - [`latest_call_at`](LeaderboardEntryBuilder::latest_call_at)
    /// - [`losses`](LeaderboardEntryBuilder::losses)
    /// - [`name`](LeaderboardEntryBuilder::name)
    /// - [`performance_score`](LeaderboardEntryBuilder::performance_score)
    /// - [`source`](LeaderboardEntryBuilder::source)
    /// - [`top_calls`](LeaderboardEntryBuilder::top_calls)
    /// - [`total_calls`](LeaderboardEntryBuilder::total_calls)
    /// - [`win_buckets`](LeaderboardEntryBuilder::win_buckets)
    /// - [`win_rate`](LeaderboardEntryBuilder::win_rate)
    /// - [`wins`](LeaderboardEntryBuilder::wins)
    pub fn build(self) -> Result<LeaderboardEntry, BuildError> {
        Ok(LeaderboardEntry {
            average_return: self
                .average_return
                .ok_or_else(|| BuildError::missing_field("average_return"))?,
            caller_id: self
                .caller_id
                .ok_or_else(|| BuildError::missing_field("caller_id"))?,
            highest_return: self
                .highest_return
                .ok_or_else(|| BuildError::missing_field("highest_return"))?,
            latest_call_at: self
                .latest_call_at
                .ok_or_else(|| BuildError::missing_field("latest_call_at"))?,
            losses: self
                .losses
                .ok_or_else(|| BuildError::missing_field("losses"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            performance_score: self
                .performance_score
                .ok_or_else(|| BuildError::missing_field("performance_score"))?,
            photo_id: self.photo_id,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            top_call: self.top_call,
            top_calls: self
                .top_calls
                .ok_or_else(|| BuildError::missing_field("top_calls"))?,
            total_calls: self
                .total_calls
                .ok_or_else(|| BuildError::missing_field("total_calls"))?,
            win_buckets: self
                .win_buckets
                .ok_or_else(|| BuildError::missing_field("win_buckets"))?,
            win_rate: self
                .win_rate
                .ok_or_else(|| BuildError::missing_field("win_rate"))?,
            wins: self.wins.ok_or_else(|| BuildError::missing_field("wins"))?,
        })
    }
}
