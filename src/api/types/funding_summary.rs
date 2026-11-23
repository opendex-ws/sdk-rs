pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct FundingSummary {
    #[serde(rename = "attributedOrigin")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributed_origin: Option<FundingLabelEvidence>,
    #[serde(rename = "attributedSource")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributed_source: Option<FundingSourcePreview>,
    #[serde(rename = "coverageStart")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage_start: Option<ReadableTimestamp>,
    /// How many distinct addresses have funded this wallet.
    #[serde(rename = "distinctSourceCount")]
    pub distinct_source_count: i64,
    /// The earliest funding transfer on record.
    #[serde(rename = "firstFunding")]
    pub first_funding: FundingEvent,
    /// The most recent funding transfer on record.
    #[serde(rename = "latestFunding")]
    pub latest_funding: FundingEvent,
    /// Funding split by sender, largest first.
    #[serde(rename = "sourceBreakdown")]
    pub source_breakdown: Vec<FundingSourceBreakdown>,
}

impl FundingSummary {
    pub fn builder() -> FundingSummaryBuilder {
        <FundingSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FundingSummaryBuilder {
    attributed_origin: Option<FundingLabelEvidence>,
    attributed_source: Option<FundingSourcePreview>,
    coverage_start: Option<ReadableTimestamp>,
    distinct_source_count: Option<i64>,
    first_funding: Option<FundingEvent>,
    latest_funding: Option<FundingEvent>,
    source_breakdown: Option<Vec<FundingSourceBreakdown>>,
}

impl FundingSummaryBuilder {
    pub fn attributed_origin(mut self, value: FundingLabelEvidence) -> Self {
        self.attributed_origin = Some(value);
        self
    }

    pub fn attributed_source(mut self, value: FundingSourcePreview) -> Self {
        self.attributed_source = Some(value);
        self
    }

    pub fn coverage_start(mut self, value: ReadableTimestamp) -> Self {
        self.coverage_start = Some(value);
        self
    }

    pub fn distinct_source_count(mut self, value: i64) -> Self {
        self.distinct_source_count = Some(value);
        self
    }

    pub fn first_funding(mut self, value: FundingEvent) -> Self {
        self.first_funding = Some(value);
        self
    }

    pub fn latest_funding(mut self, value: FundingEvent) -> Self {
        self.latest_funding = Some(value);
        self
    }

    pub fn source_breakdown(mut self, value: Vec<FundingSourceBreakdown>) -> Self {
        self.source_breakdown = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FundingSummary`].
    /// This method will fail if any of the following fields are not set:
    /// - [`distinct_source_count`](FundingSummaryBuilder::distinct_source_count)
    /// - [`first_funding`](FundingSummaryBuilder::first_funding)
    /// - [`latest_funding`](FundingSummaryBuilder::latest_funding)
    /// - [`source_breakdown`](FundingSummaryBuilder::source_breakdown)
    pub fn build(self) -> Result<FundingSummary, BuildError> {
        Ok(FundingSummary {
            attributed_origin: self.attributed_origin,
            attributed_source: self.attributed_source,
            coverage_start: self.coverage_start,
            distinct_source_count: self
                .distinct_source_count
                .ok_or_else(|| BuildError::missing_field("distinct_source_count"))?,
            first_funding: self
                .first_funding
                .ok_or_else(|| BuildError::missing_field("first_funding"))?,
            latest_funding: self
                .latest_funding
                .ok_or_else(|| BuildError::missing_field("latest_funding"))?,
            source_breakdown: self
                .source_breakdown
                .ok_or_else(|| BuildError::missing_field("source_breakdown"))?,
        })
    }
}
