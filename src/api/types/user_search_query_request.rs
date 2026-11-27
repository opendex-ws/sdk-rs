pub use crate::prelude::*;

/// Query parameters for user_search
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserSearchQueryRequest {
    /// Username substring to search for, where `%` and `_` act as wildcards. Omit it to list the top profiles by amount wagered instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
}

impl UserSearchQueryRequest {
    pub fn builder() -> UserSearchQueryRequestBuilder {
        <UserSearchQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserSearchQueryRequestBuilder {
    query: Option<String>,
}

impl UserSearchQueryRequestBuilder {
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UserSearchQueryRequest`].
    pub fn build(self) -> Result<UserSearchQueryRequest, BuildError> {
        Ok(UserSearchQueryRequest {
            query: self.query,
        })
    }
}

