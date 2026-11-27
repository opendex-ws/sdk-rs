pub use crate::prelude::*;

/// Query parameters for user_get_following
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserGetFollowingQueryRequest {
    /// Zero-based page index. Defaults to 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Maximum profiles in the page. Defaults to 20 and is capped at 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl UserGetFollowingQueryRequest {
    pub fn builder() -> UserGetFollowingQueryRequestBuilder {
        <UserGetFollowingQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserGetFollowingQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl UserGetFollowingQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserGetFollowingQueryRequest`].
    pub fn build(self) -> Result<UserGetFollowingQueryRequest, BuildError> {
        Ok(UserGetFollowingQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}

