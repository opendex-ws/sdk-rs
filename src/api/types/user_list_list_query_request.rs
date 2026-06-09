pub use crate::prelude::*;

/// Query parameters for user_list_list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserListListQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl UserListListQueryRequest {
    pub fn builder() -> UserListListQueryRequestBuilder {
        <UserListListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserListListQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl UserListListQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserListListQueryRequest`].
    pub fn build(self) -> Result<UserListListQueryRequest, BuildError> {
        Ok(UserListListQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
