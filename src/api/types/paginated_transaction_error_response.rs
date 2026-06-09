pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaginatedTransactionErrorResponse {
    #[serde(default)]
    pub data: Vec<TransactionErrorResponse>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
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
        })
    }
}
