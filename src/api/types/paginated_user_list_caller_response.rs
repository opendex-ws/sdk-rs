pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaginatedUserListCallerResponse {
    #[serde(default)]
    pub data: Vec<UserListCaller>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
}

impl PaginatedUserListCallerResponse {
    pub fn builder() -> PaginatedUserListCallerResponseBuilder {
        <PaginatedUserListCallerResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaginatedUserListCallerResponseBuilder {
    data: Option<Vec<UserListCaller>>,
    has_more: Option<bool>,
    limit: Option<i64>,
    page: Option<i64>,
}

impl PaginatedUserListCallerResponseBuilder {
    pub fn data(mut self, value: Vec<UserListCaller>) -> Self {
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

    /// Consumes the builder and constructs a [`PaginatedUserListCallerResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](PaginatedUserListCallerResponseBuilder::data)
    /// - [`has_more`](PaginatedUserListCallerResponseBuilder::has_more)
    /// - [`limit`](PaginatedUserListCallerResponseBuilder::limit)
    /// - [`page`](PaginatedUserListCallerResponseBuilder::page)
    pub fn build(self) -> Result<PaginatedUserListCallerResponse, BuildError> {
        Ok(PaginatedUserListCallerResponse {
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
