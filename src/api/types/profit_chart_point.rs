pub use crate::prelude::*;

/// A daily observation of the user's cumulative realized profit over the last 30 days, aggregated across the user's trading slots and expressed in USD.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProfitChartPoint {
    /// Seconds elapsed since `dateTimestamp` when the response was built.
    #[serde(rename = "dateAgeSeconds")]
    pub date_age_seconds: i64,
    /// Day this chart point covers.
    #[serde(rename = "dateTimestamp")]
    pub date_timestamp: i64,
    /// ISO 8601 string for `dateTimestamp`.
    #[serde(rename = "dateTimestampStr")]
    pub date_timestamp_str: String,
    /// Cumulative realized profit in USD up to this day.
    #[serde(rename = "valueUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub value_usd: f64,
}

impl ProfitChartPoint {
    pub fn builder() -> ProfitChartPointBuilder {
        <ProfitChartPointBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfitChartPointBuilder {
    date_age_seconds: Option<i64>,
    date_timestamp: Option<i64>,
    date_timestamp_str: Option<String>,
    value_usd: Option<f64>,
}

impl ProfitChartPointBuilder {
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

    pub fn value_usd(mut self, value: f64) -> Self {
        self.value_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfitChartPoint`].
    /// This method will fail if any of the following fields are not set:
    /// - [`date_age_seconds`](ProfitChartPointBuilder::date_age_seconds)
    /// - [`date_timestamp`](ProfitChartPointBuilder::date_timestamp)
    /// - [`date_timestamp_str`](ProfitChartPointBuilder::date_timestamp_str)
    /// - [`value_usd`](ProfitChartPointBuilder::value_usd)
    pub fn build(self) -> Result<ProfitChartPoint, BuildError> {
        Ok(ProfitChartPoint {
            date_age_seconds: self
                .date_age_seconds
                .ok_or_else(|| BuildError::missing_field("date_age_seconds"))?,
            date_timestamp: self
                .date_timestamp
                .ok_or_else(|| BuildError::missing_field("date_timestamp"))?,
            date_timestamp_str: self
                .date_timestamp_str
                .ok_or_else(|| BuildError::missing_field("date_timestamp_str"))?,
            value_usd: self
                .value_usd
                .ok_or_else(|| BuildError::missing_field("value_usd"))?,
        })
    }
}
