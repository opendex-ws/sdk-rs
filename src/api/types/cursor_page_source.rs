pub use crate::prelude::*;

/// Cursor source for an active-trades or completed-trades page. Omit the cursor or set it to `null` for the first page; otherwise provide the opaque cursor returned by the corresponding list response.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CursorPageSource {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Page to fetch for this trade list. Omit it for the first page. A non-`null` value is currently rejected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl CursorPageSource {
    pub fn builder() -> CursorPageSourceBuilder {
        <CursorPageSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CursorPageSourceBuilder {
    chain: Option<Chain>,
    cursor: Option<String>,
}

impl CursorPageSourceBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CursorPageSource`].
    pub fn build(self) -> Result<CursorPageSource, BuildError> {
        Ok(CursorPageSource {
            chain: self.chain,
            cursor: self.cursor,
        })
    }
}
