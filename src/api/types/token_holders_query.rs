pub use crate::prelude::*;

/// Query parameters for retrieving token holders with cursor-based pagination. Omit `cursor` to retrieve the first page.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenHoldersQuery {
    /// Page to fetch. Omit it for the first page, or pass back a cursor from an earlier holders page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl TokenHoldersQuery {
    pub fn builder() -> TokenHoldersQueryBuilder {
        <TokenHoldersQueryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenHoldersQueryBuilder {
    cursor: Option<String>,
}

impl TokenHoldersQueryBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenHoldersQuery`].
    pub fn build(self) -> Result<TokenHoldersQuery, BuildError> {
        Ok(TokenHoldersQuery {
            cursor: self.cursor,
        })
    }
}
