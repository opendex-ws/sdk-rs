pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketplaceFeedResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    pub items: Vec<MarketplaceFeedItem>,
}

impl MarketplaceFeedResponse {
    pub fn builder() -> MarketplaceFeedResponseBuilder {
        <MarketplaceFeedResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplaceFeedResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    items: Option<Vec<MarketplaceFeedItem>>,
}

impl MarketplaceFeedResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<MarketplaceFeedItem>) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketplaceFeedResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](MarketplaceFeedResponseBuilder::cursor_pagination_fields)
    /// - [`items`](MarketplaceFeedResponseBuilder::items)
    pub fn build(self) -> Result<MarketplaceFeedResponse, BuildError> {
        Ok(MarketplaceFeedResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
