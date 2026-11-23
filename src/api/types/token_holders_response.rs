pub use crate::prelude::*;

/// Paginated snapshot of current token holders with positive balances, holder counts, distribution percentages, and opaque cursors for adjacent pages.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenHoldersResponse {
    #[serde(flatten)]
    pub token_holders_snapshot_fields: TokenHoldersSnapshot,
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
}

impl TokenHoldersResponse {
    pub fn builder() -> TokenHoldersResponseBuilder {
        <TokenHoldersResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenHoldersResponseBuilder {
    token_holders_snapshot_fields: Option<TokenHoldersSnapshot>,
    cursor_pagination_fields: Option<CursorPagination>,
}

impl TokenHoldersResponseBuilder {
    pub fn token_holders_snapshot_fields(mut self, value: TokenHoldersSnapshot) -> Self {
        self.token_holders_snapshot_fields = Some(value);
        self
    }

    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenHoldersResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`token_holders_snapshot_fields`](TokenHoldersResponseBuilder::token_holders_snapshot_fields)
    /// - [`cursor_pagination_fields`](TokenHoldersResponseBuilder::cursor_pagination_fields)
    pub fn build(self) -> Result<TokenHoldersResponse, BuildError> {
        Ok(TokenHoldersResponse {
            token_holders_snapshot_fields: self
                .token_holders_snapshot_fields
                .ok_or_else(|| BuildError::missing_field("token_holders_snapshot_fields"))?,
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
        })
    }
}
