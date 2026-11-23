pub use crate::prelude::*;

/// Pagination options for listing tokens associated with the developer wallet of the token or pair identified by the request path.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenDevTokensQuery {
    /// Page to fetch. Omit it for the first page, or pass back a cursor from an earlier developer-tokens page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl TokenDevTokensQuery {
    pub fn builder() -> TokenDevTokensQueryBuilder {
        <TokenDevTokensQueryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenDevTokensQueryBuilder {
    cursor: Option<String>,
}

impl TokenDevTokensQueryBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenDevTokensQuery`].
    pub fn build(self) -> Result<TokenDevTokensQuery, BuildError> {
        Ok(TokenDevTokensQuery {
            cursor: self.cursor,
        })
    }
}
