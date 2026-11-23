pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketplaceListsResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    pub items: Vec<MarketplaceList>,
}

impl MarketplaceListsResponse {
    pub fn builder() -> MarketplaceListsResponseBuilder {
        <MarketplaceListsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplaceListsResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    items: Option<Vec<MarketplaceList>>,
}

impl MarketplaceListsResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<MarketplaceList>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketplaceListsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](MarketplaceListsResponseBuilder::cursor_pagination_fields)
    /// - [`items`](MarketplaceListsResponseBuilder::items)
    pub fn build(self) -> Result<MarketplaceListsResponse, BuildError> {
        Ok(MarketplaceListsResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
