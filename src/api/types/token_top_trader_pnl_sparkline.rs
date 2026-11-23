pub use crate::prelude::*;

/// A 90-point daily cumulative PnL series in USD for a top trader, with separate series for the selected token and the trader’s PnL across tokens.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenTopTraderPnlSparkline {
    /// The number of seconds between consecutive cumulative PnL samples. This sparkline uses 86,400 seconds, representing one UTC day.
    #[serde(rename = "intervalSeconds")]
    pub interval_seconds: i64,
    /// Daily cumulative PnL across all the trader's tokens, index-aligned with `tokenPnlUsd`.
    #[serde(rename = "overallPnlUsd")]
    pub overall_pnl_usd: Vec<f64>,
    /// When the first sample was taken. Combine it with `intervalSeconds` to time the later ones.
    #[serde(rename = "startsAtTimestamp")]
    pub starts_at_timestamp: i64,
    /// The UTC start time of the first PnL sample as an ISO 8601 timestamp string. It represents the same instant as `startsAtTimestamp`.
    #[serde(rename = "startsAtTimestampStr")]
    pub starts_at_timestamp_str: String,
    /// Daily cumulative PnL for this token, index-aligned with `overallPnlUsd`.
    #[serde(rename = "tokenPnlUsd")]
    pub token_pnl_usd: Vec<f64>,
}

impl TokenTopTraderPnlSparkline {
    pub fn builder() -> TokenTopTraderPnlSparklineBuilder {
        <TokenTopTraderPnlSparklineBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenTopTraderPnlSparklineBuilder {
    interval_seconds: Option<i64>,
    overall_pnl_usd: Option<Vec<f64>>,
    starts_at_timestamp: Option<i64>,
    starts_at_timestamp_str: Option<String>,
    token_pnl_usd: Option<Vec<f64>>,
}

impl TokenTopTraderPnlSparklineBuilder {
    pub fn interval_seconds(mut self, value: i64) -> Self {
        self.interval_seconds = Some(value);
        self
    }

    pub fn overall_pnl_usd(mut self, value: Vec<f64>) -> Self {
        self.overall_pnl_usd = Some(value);
        self
    }

    pub fn starts_at_timestamp(mut self, value: i64) -> Self {
        self.starts_at_timestamp = Some(value);
        self
    }

    pub fn starts_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.starts_at_timestamp_str = Some(value.into());
        self
    }

    pub fn token_pnl_usd(mut self, value: Vec<f64>) -> Self {
        self.token_pnl_usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenTopTraderPnlSparkline`].
    /// This method will fail if any of the following fields are not set:
    /// - [`interval_seconds`](TokenTopTraderPnlSparklineBuilder::interval_seconds)
    /// - [`overall_pnl_usd`](TokenTopTraderPnlSparklineBuilder::overall_pnl_usd)
    /// - [`starts_at_timestamp`](TokenTopTraderPnlSparklineBuilder::starts_at_timestamp)
    /// - [`starts_at_timestamp_str`](TokenTopTraderPnlSparklineBuilder::starts_at_timestamp_str)
    /// - [`token_pnl_usd`](TokenTopTraderPnlSparklineBuilder::token_pnl_usd)
    pub fn build(self) -> Result<TokenTopTraderPnlSparkline, BuildError> {
        Ok(TokenTopTraderPnlSparkline {
            interval_seconds: self
                .interval_seconds
                .ok_or_else(|| BuildError::missing_field("interval_seconds"))?,
            overall_pnl_usd: self
                .overall_pnl_usd
                .ok_or_else(|| BuildError::missing_field("overall_pnl_usd"))?,
            starts_at_timestamp: self
                .starts_at_timestamp
                .ok_or_else(|| BuildError::missing_field("starts_at_timestamp"))?,
            starts_at_timestamp_str: self
                .starts_at_timestamp_str
                .ok_or_else(|| BuildError::missing_field("starts_at_timestamp_str"))?,
            token_pnl_usd: self
                .token_pnl_usd
                .ok_or_else(|| BuildError::missing_field("token_pnl_usd"))?,
        })
    }
}
