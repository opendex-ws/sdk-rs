pub use crate::prelude::*;

/// A timestamp represented by three equivalent values for the same instant: Unix epoch milliseconds, an ISO 8601 string, and its non-negative whole-second age when the response is generated.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReadableTimestamp {
    /// Seconds elapsed since `timestamp` when the response was built. Future timestamps report 0.
    #[serde(rename = "ageSeconds")]
    pub age_seconds: i64,
    /// The represented instant as Unix epoch milliseconds.
    pub timestamp: i64,
    /// The represented instant as an ISO 8601 timestamp string.
    #[serde(rename = "timestampStr")]
    pub timestamp_str: String,
}

impl ReadableTimestamp {
    pub fn builder() -> ReadableTimestampBuilder {
        <ReadableTimestampBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReadableTimestampBuilder {
    age_seconds: Option<i64>,
    timestamp: Option<i64>,
    timestamp_str: Option<String>,
}

impl ReadableTimestampBuilder {
    pub fn age_seconds(mut self, value: i64) -> Self {
        self.age_seconds = Some(value);
        self
    }

    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }

    pub fn timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.timestamp_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ReadableTimestamp`].
    /// This method will fail if any of the following fields are not set:
    /// - [`age_seconds`](ReadableTimestampBuilder::age_seconds)
    /// - [`timestamp`](ReadableTimestampBuilder::timestamp)
    /// - [`timestamp_str`](ReadableTimestampBuilder::timestamp_str)
    pub fn build(self) -> Result<ReadableTimestamp, BuildError> {
        Ok(ReadableTimestamp {
            age_seconds: self
                .age_seconds
                .ok_or_else(|| BuildError::missing_field("age_seconds"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            timestamp_str: self
                .timestamp_str
                .ok_or_else(|| BuildError::missing_field("timestamp_str"))?,
        })
    }
}
