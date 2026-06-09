pub use crate::prelude::*;

/// Query parameters for user_get_favourites
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserGetFavouritesQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl UserGetFavouritesQueryRequest {
    pub fn builder() -> UserGetFavouritesQueryRequestBuilder {
        <UserGetFavouritesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserGetFavouritesQueryRequestBuilder {
    page: Option<i64>,
    limit: Option<i64>,
}

impl UserGetFavouritesQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserGetFavouritesQueryRequest`].
    pub fn build(self) -> Result<UserGetFavouritesQueryRequest, BuildError> {
        Ok(UserGetFavouritesQueryRequest {
            page: self.page,
            limit: self.limit,
        })
    }
}
