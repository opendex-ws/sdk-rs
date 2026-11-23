pub use crate::prelude::*;

/// A page of commission records with its effective zero-based page index, page limit, and an indicator of whether additional pages are available.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PaginatedCommissionResponse {
    /// Commission records for this page, newest first.
    pub data: Vec<CommissionItem>,
    /// Whether more records exist after this page.
    #[serde(rename = "hasMore")]
    pub has_more: bool,
    /// Maximum records in the page. Defaults to 20 and is capped at 100.
    pub limit: i64,
    /// Zero-based index of this page. Defaults to 0.
    pub page: i64,
    /// Total number of items across every page for the same filters.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
}

impl PaginatedCommissionResponse {
    pub fn builder() -> PaginatedCommissionResponseBuilder {
        <PaginatedCommissionResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaginatedCommissionResponseBuilder {
    data: Option<Vec<CommissionItem>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
    total_count: Option<i64>,
}

impl PaginatedCommissionResponseBuilder {
    pub fn data(mut self, value: Vec<CommissionItem>) -> Self {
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

    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PaginatedCommissionResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PaginatedCommissionResponseBuilder::data)
    /// - [`has_more`](PaginatedCommissionResponseBuilder::has_more)
    /// - [`limit`](PaginatedCommissionResponseBuilder::limit)
    /// - [`page`](PaginatedCommissionResponseBuilder::page)
    pub fn build(self) -> Result<PaginatedCommissionResponse, BuildError> {
        Ok(PaginatedCommissionResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
            limit: self
                .limit
                .ok_or_else(|| BuildError::missing_field("limit"))?,
            page: self.page.ok_or_else(|| BuildError::missing_field("page"))?,
            total_count: self.total_count,
        })
    }
}
