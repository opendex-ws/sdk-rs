pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PaginatedUserListResponse {
    #[serde(default)]
    pub data: Vec<UserListResponse>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
}

impl PaginatedUserListResponse {
    pub fn builder() -> PaginatedUserListResponseBuilder {
        <PaginatedUserListResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaginatedUserListResponseBuilder {
    data: Option<Vec<UserListResponse>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl PaginatedUserListResponseBuilder {
    pub fn data(mut self, value: Vec<UserListResponse>) -> Self {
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

    /// Consumes the builder and constructs a [`PaginatedUserListResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PaginatedUserListResponseBuilder::data)
    /// - [`has_more`](PaginatedUserListResponseBuilder::has_more)
    /// - [`limit`](PaginatedUserListResponseBuilder::limit)
    /// - [`page`](PaginatedUserListResponseBuilder::page)
    pub fn build(self) -> Result<PaginatedUserListResponse, BuildError> {
        Ok(PaginatedUserListResponse {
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
