pub use crate::prelude::*;

/// A paginated response containing profile records and pagination metadata.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PaginatedProfileResponse {
    /// Profile records included in this page of results.
    pub data: Vec<ProfileResponse>,
    /// Whether more profiles exist after this page.
    #[serde(rename = "hasMore")]
    pub has_more: bool,
    /// Maximum profiles in the page. Defaults to 20 and is capped at 100.
    pub limit: i64,
    /// Zero-based index of this page. Defaults to 0.
    pub page: i64,
    /// Total number of items across every page for the same filters.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
}

impl PaginatedProfileResponse {
    pub fn builder() -> PaginatedProfileResponseBuilder {
        <PaginatedProfileResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaginatedProfileResponseBuilder {
    data: Option<Vec<ProfileResponse>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
    total_count: Option<i64>,
}

impl PaginatedProfileResponseBuilder {
    pub fn data(mut self, value: Vec<ProfileResponse>) -> Self {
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

    /// Consumes the builder and constructs a [`PaginatedProfileResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PaginatedProfileResponseBuilder::data)
    /// - [`has_more`](PaginatedProfileResponseBuilder::has_more)
    /// - [`limit`](PaginatedProfileResponseBuilder::limit)
    /// - [`page`](PaginatedProfileResponseBuilder::page)
    pub fn build(self) -> Result<PaginatedProfileResponse, BuildError> {
        Ok(PaginatedProfileResponse {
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
