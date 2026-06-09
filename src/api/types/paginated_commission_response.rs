pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaginatedCommissionResponse {
    #[serde(default)]
    pub data: Vec<CommissionItem>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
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
        })
    }
}
