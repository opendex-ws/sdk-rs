pub use crate::prelude::*;

/// Response of `GET /v2/profiles/search`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProfileSearchResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    pub items: Vec<ProfileIdentity>,
    /// Total matching handles across every page.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
}

impl ProfileSearchResponse {
    pub fn builder() -> ProfileSearchResponseBuilder {
        <ProfileSearchResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileSearchResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    items: Option<Vec<ProfileIdentity>>,
    total_count: Option<i64>,
}

impl ProfileSearchResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<ProfileIdentity>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileSearchResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](ProfileSearchResponseBuilder::cursor_pagination_fields)
    /// - [`items`](ProfileSearchResponseBuilder::items)
    pub fn build(self) -> Result<ProfileSearchResponse, BuildError> {
        Ok(ProfileSearchResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
            total_count: self.total_count,
        })
    }
}
