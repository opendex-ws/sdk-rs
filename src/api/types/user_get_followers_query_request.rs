pub use crate::prelude::*;

/// Query parameters for user_get_followers
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserGetFollowersQueryRequest {
    /// Zero-based page index. Defaults to 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Maximum profiles in the page. Defaults to 20 and is capped at 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl UserGetFollowersQueryRequest {
    pub fn builder() -> UserGetFollowersQueryRequestBuilder {
        <UserGetFollowersQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserGetFollowersQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl UserGetFollowersQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserGetFollowersQueryRequest`].
    pub fn build(self) -> Result<UserGetFollowersQueryRequest, BuildError> {
        Ok(UserGetFollowersQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}

