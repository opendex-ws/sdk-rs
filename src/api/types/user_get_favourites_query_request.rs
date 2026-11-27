pub use crate::prelude::*;

/// Query parameters for user_get_favourites
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UserGetFavouritesQueryRequest {
    /// Cursor from a previous page. Omit it for the first page. Each page holds 50 favourites.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl UserGetFavouritesQueryRequest {
    pub fn builder() -> UserGetFavouritesQueryRequestBuilder {
        <UserGetFavouritesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserGetFavouritesQueryRequestBuilder {
    cursor: Option<String>,
}

impl UserGetFavouritesQueryRequestBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UserGetFavouritesQueryRequest`].
    pub fn build(self) -> Result<UserGetFavouritesQueryRequest, BuildError> {
        Ok(UserGetFavouritesQueryRequest {
            cursor: self.cursor,
        })
    }
}

