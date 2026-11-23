pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MarketplaceStopOut {
    /// Unix epoch milliseconds.
    #[serde(rename = "calculatedAtTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculated_at_timestamp: Option<i64>,
    /// ISO 8601 timestamp string.
    #[serde(rename = "calculatedAtTimestampStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculated_at_timestamp_str: Option<String>,
    /// Unix epoch milliseconds.
    #[serde(rename = "cohortStartTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cohort_start_timestamp: Option<i64>,
    /// ISO 8601 timestamp string.
    #[serde(rename = "cohortStartTimestampStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cohort_start_timestamp_str: Option<String>,
    pub coverage: MarketplaceStopOutCoverage,
    #[serde(rename = "modelVersion")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_version: Option<String>,
    /// Unix epoch milliseconds.
    #[serde(rename = "observationWatermarkTimestamp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observation_watermark_timestamp: Option<i64>,
    /// ISO 8601 timestamp string.
    #[serde(rename = "observationWatermarkTimestampStr")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observation_watermark_timestamp_str: Option<String>,
    #[serde(rename = "pendingCalls")]
    pub pending_calls: i64,
    #[serde(rename = "resolvedCalls")]
    pub resolved_calls: i64,
    pub state: MarketplaceMetricState,
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "stopOutRatePct")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::core::number_serializers::option")]
    pub stop_out_rate_pct: Option<f64>,
    #[serde(rename = "stopOuts")]
    pub stop_outs: i64,
    #[serde(rename = "targetHits")]
    pub target_hits: i64,
    #[serde(rename = "unavailableCalls")]
    pub unavailable_calls: i64,
}

impl MarketplaceStopOut {
    pub fn builder() -> MarketplaceStopOutBuilder {
        <MarketplaceStopOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplaceStopOutBuilder {
    calculated_at_timestamp: Option<i64>,
    calculated_at_timestamp_str: Option<String>,
    cohort_start_timestamp: Option<i64>,
    cohort_start_timestamp_str: Option<String>,
    coverage: Option<MarketplaceStopOutCoverage>,
    model_version: Option<String>,
    observation_watermark_timestamp: Option<i64>,
    observation_watermark_timestamp_str: Option<String>,
    pending_calls: Option<i64>,
    resolved_calls: Option<i64>,
    state: Option<MarketplaceMetricState>,
    stop_out_rate_pct: Option<f64>,
    stop_outs: Option<i64>,
    target_hits: Option<i64>,
    unavailable_calls: Option<i64>,
}

impl MarketplaceStopOutBuilder {
    pub fn calculated_at_timestamp(mut self, value: i64) -> Self {
        self.calculated_at_timestamp = Some(value);
        self
    }

    pub fn calculated_at_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.calculated_at_timestamp_str = Some(value.into());
        self
    }

    pub fn cohort_start_timestamp(mut self, value: i64) -> Self {
        self.cohort_start_timestamp = Some(value);
        self
    }

    pub fn cohort_start_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.cohort_start_timestamp_str = Some(value.into());
        self
    }

    pub fn coverage(mut self, value: MarketplaceStopOutCoverage) -> Self {
        self.coverage = Some(value);
        self
    }

    pub fn model_version(mut self, value: impl Into<String>) -> Self {
        self.model_version = Some(value.into());
        self
    }

    pub fn observation_watermark_timestamp(mut self, value: i64) -> Self {
        self.observation_watermark_timestamp = Some(value);
        self
    }

    pub fn observation_watermark_timestamp_str(mut self, value: impl Into<String>) -> Self {
        self.observation_watermark_timestamp_str = Some(value.into());
        self
    }

    pub fn pending_calls(mut self, value: i64) -> Self {
        self.pending_calls = Some(value);
        self
    }

    pub fn resolved_calls(mut self, value: i64) -> Self {
        self.resolved_calls = Some(value);
        self
    }

    pub fn state(mut self, value: MarketplaceMetricState) -> Self {
        self.state = Some(value);
        self
    }

    pub fn stop_out_rate_pct(mut self, value: f64) -> Self {
        self.stop_out_rate_pct = Some(value);
        self
    }

    pub fn stop_outs(mut self, value: i64) -> Self {
        self.stop_outs = Some(value);
        self
    }

    pub fn target_hits(mut self, value: i64) -> Self {
        self.target_hits = Some(value);
        self
    }

    pub fn unavailable_calls(mut self, value: i64) -> Self {
        self.unavailable_calls = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketplaceStopOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`coverage`](MarketplaceStopOutBuilder::coverage)
    /// - [`pending_calls`](MarketplaceStopOutBuilder::pending_calls)
    /// - [`resolved_calls`](MarketplaceStopOutBuilder::resolved_calls)
    /// - [`state`](MarketplaceStopOutBuilder::state)
    /// - [`stop_outs`](MarketplaceStopOutBuilder::stop_outs)
    /// - [`target_hits`](MarketplaceStopOutBuilder::target_hits)
    /// - [`unavailable_calls`](MarketplaceStopOutBuilder::unavailable_calls)
    pub fn build(self) -> Result<MarketplaceStopOut, BuildError> {
        Ok(MarketplaceStopOut {
            calculated_at_timestamp: self.calculated_at_timestamp,
            calculated_at_timestamp_str: self.calculated_at_timestamp_str,
            cohort_start_timestamp: self.cohort_start_timestamp,
            cohort_start_timestamp_str: self.cohort_start_timestamp_str,
            coverage: self
                .coverage
                .ok_or_else(|| BuildError::missing_field("coverage"))?,
            model_version: self.model_version,
            observation_watermark_timestamp: self.observation_watermark_timestamp,
            observation_watermark_timestamp_str: self.observation_watermark_timestamp_str,
            pending_calls: self
                .pending_calls
                .ok_or_else(|| BuildError::missing_field("pending_calls"))?,
            resolved_calls: self
                .resolved_calls
                .ok_or_else(|| BuildError::missing_field("resolved_calls"))?,
            state: self
                .state
                .ok_or_else(|| BuildError::missing_field("state"))?,
            stop_out_rate_pct: self.stop_out_rate_pct,
            stop_outs: self
                .stop_outs
                .ok_or_else(|| BuildError::missing_field("stop_outs"))?,
            target_hits: self
                .target_hits
                .ok_or_else(|| BuildError::missing_field("target_hits"))?,
            unavailable_calls: self
                .unavailable_calls
                .ok_or_else(|| BuildError::missing_field("unavailable_calls"))?,
        })
    }
}
