pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaginatedProfileResponse {
    #[serde(default)]
    pub data: Vec<ProfileResponse>,
    #[serde(rename = "hasMore")]
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub limit: i64,
    #[serde(default)]
    pub page: i64,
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
        })
    }
}
