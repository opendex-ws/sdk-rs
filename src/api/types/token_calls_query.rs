pub use crate::prelude::*;

/// Optional cursor for paginating the token calls feed.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TokenCallsQuery {
    /// Page to fetch. Omit it for the first page, or pass back a cursor from an earlier calls page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl TokenCallsQuery {
    pub fn builder() -> TokenCallsQueryBuilder {
        <TokenCallsQueryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenCallsQueryBuilder {
    cursor: Option<String>,
}

impl TokenCallsQueryBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenCallsQuery`].
    pub fn build(self) -> Result<TokenCallsQuery, BuildError> {
        Ok(TokenCallsQuery {
            cursor: self.cursor,
        })
    }
}
