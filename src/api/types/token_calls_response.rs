pub use crate::prelude::*;

/// A page of token-call records in `calls`, with opaque cursor metadata for navigating to adjacent pages.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenCallsResponse {
    #[serde(flatten)]
    pub cursor_pagination_fields: CursorPagination,
    /// Calls in this page, newest first. A page holds up to 20.
    pub calls: Vec<WatchlistCallItem>,
}

impl TokenCallsResponse {
    pub fn builder() -> TokenCallsResponseBuilder {
        <TokenCallsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenCallsResponseBuilder {
    cursor_pagination_fields: Option<CursorPagination>,
    calls: Option<Vec<WatchlistCallItem>>,
}

impl TokenCallsResponseBuilder {
    pub fn cursor_pagination_fields(mut self, value: CursorPagination) -> Self {
        self.cursor_pagination_fields = Some(value);
        self
    }

    pub fn calls(mut self, value: Vec<WatchlistCallItem>) -> Self {
        self.calls = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenCallsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cursor_pagination_fields`](TokenCallsResponseBuilder::cursor_pagination_fields)
    /// - [`calls`](TokenCallsResponseBuilder::calls)
    pub fn build(self) -> Result<TokenCallsResponse, BuildError> {
        Ok(TokenCallsResponse {
            cursor_pagination_fields: self
                .cursor_pagination_fields
                .ok_or_else(|| BuildError::missing_field("cursor_pagination_fields"))?,
            calls: self
                .calls
                .ok_or_else(|| BuildError::missing_field("calls"))?,
        })
    }
}
