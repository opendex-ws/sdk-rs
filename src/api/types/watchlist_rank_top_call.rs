pub use crate::prelude::*;

/// A ranked token call in a watchlist summary, identifying the token, its non-negative performance multiplier, and when it was called.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WatchlistRankTopCall {
    /// How long ago the call was made.
    #[serde(rename = "calledAtAgeSeconds")]
    pub called_at_age_seconds: i64,
    /// Unix epoch timestamp of the call, in milliseconds.
    #[serde(rename = "calledAtTimestamp")]
    pub called_at_timestamp: i64,
    /// ISO 8601 representation of the call timestamp, corresponding to `calledAtTimestamp`.
    #[serde(rename = "calledAtTimestampStr")]
    pub called_at_timestamp_str: String,
    /// Return multiplier for the call. A negative return is invalid and reports 1 instead.
    #[serde(with = "crate::core::number_serializers")]
    pub multiplier: f64,
    /// The token's address, chain, and symbol.
    pub token: WatchlistRankTokenIdentity,
}

impl WatchlistRankTopCall {
    pub fn builder() -> WatchlistRankTopCallBuilder {
        <WatchlistRankTopCallBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistRankTopCallBuilder {
    called_at_age_seconds: Option<i64>,
    called_at_timestamp: Option<i64>,
    called_at_timestamp_str: Option<String>,
    multiplier: Option<f64>,
    token: Option<WatchlistRankTokenIdentity>,
}

impl WatchlistRankTopCallBuilder {
    pub fn called_at_age_seconds(mut self, value: i64) -> Self {
        self.called_at_age_seconds = Some(value);
        self
    }

    pub fn called_at_timestamp(mut self, value: i64) -> Self {
        self.called_at_timestamp = Some(value);
        self
    }

    pub fn called_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.called_at_timestamp_str = Some(value.into());
        self
    }

    pub fn multiplier(mut self, value: f64) -> Self {
        self.multiplier = Some(value);
        self
    }

    pub fn token(mut self, value: WatchlistRankTokenIdentity) -> Self {
        self.token = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistRankTopCall`].
    /// This method will fail if any of the following fields are not set:
    /// - [`called_at_age_seconds`](WatchlistRankTopCallBuilder::called_at_age_seconds)
    /// - [`called_at_timestamp`](WatchlistRankTopCallBuilder::called_at_timestamp)
    /// - [`called_at_timestamp_str`](WatchlistRankTopCallBuilder::called_at_timestamp_str)
    /// - [`multiplier`](WatchlistRankTopCallBuilder::multiplier)
    /// - [`token`](WatchlistRankTopCallBuilder::token)
    pub fn build(self) -> Result<WatchlistRankTopCall, BuildError> {
        Ok(WatchlistRankTopCall {
            called_at_age_seconds: self
                .called_at_age_seconds
                .ok_or_else(|| BuildError::missing_field("called_at_age_seconds"))?,
            called_at_timestamp: self
                .called_at_timestamp
                .ok_or_else(|| BuildError::missing_field("called_at_timestamp"))?,
            called_at_timestamp_str: self
                .called_at_timestamp_str
                .ok_or_else(|| BuildError::missing_field("called_at_timestamp_str"))?,
            multiplier: self
                .multiplier
                .ok_or_else(|| BuildError::missing_field("multiplier"))?,
            token: self
                .token
                .ok_or_else(|| BuildError::missing_field("token"))?,
        })
    }
}
