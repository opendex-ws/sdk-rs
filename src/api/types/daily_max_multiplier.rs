pub use crate::prelude::*;

/// Daily maximum multiplier for a UTC calendar day, expressed in factor units where 2 means 2×. Includes the day's UTC start timestamp, its ISO 8601 representation, and the timestamp's non-negative age in whole seconds at response time.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DailyMaxMultiplier {
    /// Seconds elapsed since `dateTimestamp` when the response was built.
    #[serde(rename = "dateAgeSeconds")]
    pub date_age_seconds: i64,
    /// Start of the UTC day this record covers.
    #[serde(rename = "dateTimestamp")]
    pub date_timestamp: i64,
    /// ISO 8601 string for `dateTimestamp`.
    #[serde(rename = "dateTimestampStr")]
    pub date_timestamp_str: String,
    /// Highest multiplier the user reached on this day.
    #[serde(with = "crate::core::number_serializers")]
    pub multiplier: f64,
}

impl DailyMaxMultiplier {
    pub fn builder() -> DailyMaxMultiplierBuilder {
        <DailyMaxMultiplierBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DailyMaxMultiplierBuilder {
    date_age_seconds: Option<i64>,
    date_timestamp: Option<i64>,
    date_timestamp_str: Option<String>,
    multiplier: Option<f64>,
}

impl DailyMaxMultiplierBuilder {
    pub fn date_age_seconds(mut self, value: i64) -> Self {
        self.date_age_seconds = Some(value);
        self
    }

    pub fn date_timestamp(mut self, value: i64) -> Self {
        self.date_timestamp = Some(value);
        self
    }

    pub fn date_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.date_timestamp_str = Some(value.into());
        self
    }

    pub fn multiplier(mut self, value: f64) -> Self {
        self.multiplier = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DailyMaxMultiplier`].
    /// This method will fail if any of the following fields are not set:
    /// - [`date_age_seconds`](DailyMaxMultiplierBuilder::date_age_seconds)
    /// - [`date_timestamp`](DailyMaxMultiplierBuilder::date_timestamp)
    /// - [`date_timestamp_str`](DailyMaxMultiplierBuilder::date_timestamp_str)
    /// - [`multiplier`](DailyMaxMultiplierBuilder::multiplier)
    pub fn build(self) -> Result<DailyMaxMultiplier, BuildError> {
        Ok(DailyMaxMultiplier {
            date_age_seconds: self
                .date_age_seconds
                .ok_or_else(|| BuildError::missing_field("date_age_seconds"))?,
            date_timestamp: self
                .date_timestamp
                .ok_or_else(|| BuildError::missing_field("date_timestamp"))?,
            date_timestamp_str: self
                .date_timestamp_str
                .ok_or_else(|| BuildError::missing_field("date_timestamp_str"))?,
            multiplier: self
                .multiplier
                .ok_or_else(|| BuildError::missing_field("multiplier"))?,
        })
    }
}
