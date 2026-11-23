pub use crate::prelude::*;

/// A page of token swap records with cursor-pagination metadata.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenSwapsResponse {
    #[serde(flatten)]
    pub cursor_pagination_with_limit_fields: CursorPaginationWithLimit,
    /// Swap records in this page. Empty when there are none.
    pub swaps: Vec<TokenSwap>,
}

impl TokenSwapsResponse {
    pub fn builder() -> TokenSwapsResponseBuilder {
        <TokenSwapsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenSwapsResponseBuilder {
    cursor_pagination_with_limit_fields: Option<CursorPaginationWithLimit>,
    swaps: Option<Vec<TokenSwap>>,
}

impl TokenSwapsResponseBuilder {
    pub fn cursor_pagination_with_limit_fields(mut self, value: CursorPaginationWithLimit) -> Self {
        self.cursor_pagination_with_limit_fields = Some(value);
        self
    }

    pub fn swaps(mut self, value: Vec<TokenSwap>) -> Self {
        self.swaps = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenSwapsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_with_limit_fields`](TokenSwapsResponseBuilder::cursor_pagination_with_limit_fields)
    /// - [`swaps`](TokenSwapsResponseBuilder::swaps)
    pub fn build(self) -> Result<TokenSwapsResponse, BuildError> {
        Ok(TokenSwapsResponse {
            cursor_pagination_with_limit_fields: self
                .cursor_pagination_with_limit_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_with_limit_fields"))?,
            swaps: self
                .swaps
                .ok_or_else(|| BuildError::missing_field("swaps"))?,
        })
    }
}
