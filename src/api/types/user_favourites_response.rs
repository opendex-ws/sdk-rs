pub use crate::prelude::*;

/// A cursor-paginated response containing the authenticated user's favourite tokens. Use the cursor fields as opaque values to navigate between pages.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UserFavouritesResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Favourite tokens on this page, ordered by token address.
    pub favourites: Vec<UserFavouriteToken>,
    /// Total number of items across every page for the same filters.
    #[serde(rename = "totalCount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<i64>,
}

impl UserFavouritesResponse {
    pub fn builder() -> UserFavouritesResponseBuilder {
        <UserFavouritesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserFavouritesResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    favourites: Option<Vec<UserFavouriteToken>>,
    total_count: Option<i64>,
}

impl UserFavouritesResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn favourites(mut self, value: Vec<UserFavouriteToken>) -> Self {
        self.favourites = Some(value);
        self
    }

    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserFavouritesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](UserFavouritesResponseBuilder::cursor_pagination_fields)
    /// - [`favourites`](UserFavouritesResponseBuilder::favourites)
    pub fn build(self) -> Result<UserFavouritesResponse, BuildError> {
        Ok(UserFavouritesResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            favourites: self
                .favourites
                .ok_or_else(|| BuildError::missing_field("favourites"))?,
            total_count: self.total_count,
        })
    }
}
