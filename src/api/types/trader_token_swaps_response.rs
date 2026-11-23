pub use crate::prelude::*;

/// A cursor-paginated page of trader token swap records with opaque pagination cursors.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TraderTokenSwapsResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Swap records on this page.
    pub swaps: Vec<TraderTokenSwapEntry>,
}

impl TraderTokenSwapsResponse {
    pub fn builder() -> TraderTokenSwapsResponseBuilder {
        <TraderTokenSwapsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TraderTokenSwapsResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    swaps: Option<Vec<TraderTokenSwapEntry>>,
}

impl TraderTokenSwapsResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn swaps(mut self, value: Vec<TraderTokenSwapEntry>) -> Self {
        self.swaps = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TraderTokenSwapsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](TraderTokenSwapsResponseBuilder::cursor_pagination_fields)
    /// - [`swaps`](TraderTokenSwapsResponseBuilder::swaps)
    pub fn build(self) -> Result<TraderTokenSwapsResponse, BuildError> {
        Ok(TraderTokenSwapsResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            swaps: self
                .swaps
                .ok_or_else(|| BuildError::missing_field("swaps"))?,
        })
    }
}
