pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScannerResponse {
    #[serde(default)]
    pub data: Vec<ScannerPairResponse>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    /// Fixed page size. Always 100.
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
    #[serde(default)]
    pub stats: ScannerStatsResponse,
    #[serde(rename = "totalRows")]
    #[serde(default)]
    pub total_rows: i64,
}

impl ScannerResponse {
    pub fn builder() -> ScannerResponseBuilder {
        <ScannerResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerResponseBuilder {
    data: Option<Vec<ScannerPairResponse>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
    stats: Option<ScannerStatsResponse>,
    total_rows: Option<i64>,
}

impl ScannerResponseBuilder {
    pub fn data(mut self, value: Vec<ScannerPairResponse>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn stats(mut self, value: ScannerStatsResponse) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn total_rows(mut self, value: i64) -> Self {
        self.total_rows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ScannerResponseBuilder::data)
    /// - [`has_more`](ScannerResponseBuilder::has_more)
    /// - [`limit`](ScannerResponseBuilder::limit)
    /// - [`page`](ScannerResponseBuilder::page)
    /// - [`stats`](ScannerResponseBuilder::stats)
    /// - [`total_rows`](ScannerResponseBuilder::total_rows)
    pub fn build(self) -> Result<ScannerResponse, BuildError> {
        Ok(ScannerResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
            limit: self
                .limit
                .ok_or_else(|| BuildError::missing_field("limit"))?,
            page: self.page.ok_or_else(|| BuildError::missing_field("page"))?,
            stats: self
                .stats
                .ok_or_else(|| BuildError::missing_field("stats"))?,
            total_rows: self
                .total_rows
                .ok_or_else(|| BuildError::missing_field("total_rows"))?,
        })
    }
}
