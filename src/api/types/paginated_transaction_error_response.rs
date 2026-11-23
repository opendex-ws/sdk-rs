pub use crate::prelude::*;

/// A page of failed transaction error records, including its zero-based page number, effective page-size limit, and whether more records are available.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaginatedTransactionErrorResponse {
    /// Error records for this page, newest first.
    pub data: Vec<TransactionErrorResponse>,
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

impl PaginatedTransactionErrorResponse {
    pub fn builder() -> PaginatedTransactionErrorResponseBuilder {
        <PaginatedTransactionErrorResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaginatedTransactionErrorResponseBuilder {
    data: Option<Vec<TransactionErrorResponse>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
    total_count: Option<i64>,
}

impl PaginatedTransactionErrorResponseBuilder {
    pub fn data(mut self, value: Vec<TransactionErrorResponse>) -> Self {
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

    /// Consumes the builder and constructs a [`PaginatedTransactionErrorResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PaginatedTransactionErrorResponseBuilder::data)
    /// - [`has_more`](PaginatedTransactionErrorResponseBuilder::has_more)
    /// - [`limit`](PaginatedTransactionErrorResponseBuilder::limit)
    /// - [`page`](PaginatedTransactionErrorResponseBuilder::page)
    pub fn build(self) -> Result<PaginatedTransactionErrorResponse, BuildError> {
        Ok(PaginatedTransactionErrorResponse {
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
