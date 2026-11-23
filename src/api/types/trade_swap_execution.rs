pub use crate::prelude::*;

/// Details of a confirmed swap’s chain execution, including its transaction hash, trading platform, fees, and timestamps.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradeSwapExecution {
    #[serde(flatten)]
    pub platform_info_fields: PlatformInfo,
    /// Seconds elapsed since `timestamp` when the response was built.
    #[serde(rename = "ageSeconds")]
    pub age_seconds: i64,
    /// Transaction fee paid for the swap, in native currency and USD.
    pub fees: TradeSwapExecutionFees,
    /// When the swap executed.
    pub timestamp: i64,
    /// ISO 8601 string for `timestamp`.
    #[serde(rename = "timestampStr")]
    pub timestamp_str: String,
    /// On-chain transaction hash for the swap.
    #[serde(rename = "txHash")]
    pub tx_hash: String,
}

impl TradeSwapExecution {
    pub fn builder() -> TradeSwapExecutionBuilder {
        <TradeSwapExecutionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeSwapExecutionBuilder {
    platform_info_fields: Option<PlatformInfo>,
    age_seconds: Option<i64>,
    fees: Option<TradeSwapExecutionFees>,
    timestamp: Option<i64>,
    timestamp_str: Option<String>,
    tx_hash: Option<String>,
}

impl TradeSwapExecutionBuilder {
    pub fn platform_info_fields(mut self, value: PlatformInfo) -> Self {
        self.platform_info_fields = Some(value);
        self
    }

    pub fn age_seconds(mut self, value: i64) -> Self {
        self.age_seconds = Some(value);
        self
    }

    pub fn fees(mut self, value: TradeSwapExecutionFees) -> Self {
        self.fees = Some(value);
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

    pub fn tx_hash(mut self, value: impl Into<String>) -> Self {
        self.tx_hash = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TradeSwapExecution`].
    /// This method will fail if any of the following fields are not set:
    /// - [`platform_info_fields`](TradeSwapExecutionBuilder::platform_info_fields)
    /// - [`age_seconds`](TradeSwapExecutionBuilder::age_seconds)
    /// - [`fees`](TradeSwapExecutionBuilder::fees)
    /// - [`timestamp`](TradeSwapExecutionBuilder::timestamp)
    /// - [`timestamp_str`](TradeSwapExecutionBuilder::timestamp_str)
    /// - [`tx_hash`](TradeSwapExecutionBuilder::tx_hash)
    pub fn build(self) -> Result<TradeSwapExecution, BuildError> {
        Ok(TradeSwapExecution {
            platform_info_fields: self
                .platform_info_fields
                .ok_or_else(|| BuildError::missing_field("platform_info_fields"))?,
            age_seconds: self
                .age_seconds
                .ok_or_else(|| BuildError::missing_field("age_seconds"))?,
            fees: self.fees.ok_or_else(|| BuildError::missing_field("fees"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            timestamp_str: self
                .timestamp_str
                .ok_or_else(|| BuildError::missing_field("timestamp_str"))?,
            tx_hash: self
                .tx_hash
                .ok_or_else(|| BuildError::missing_field("tx_hash"))?,
        })
    }
}
