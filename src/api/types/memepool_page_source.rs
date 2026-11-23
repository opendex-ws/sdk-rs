pub use crate::prelude::*;

/// Options for retrieving one page from a memepool phase. Use the opaque cursor from that phase’s previous response with the same filter to request the next page; omit it for the first page. You may supply a TokenFilter.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MemepoolPageSource {
    /// Page to fetch. Omit it for the first page. A cursor only works with the filters it was issued for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Extra filters for this phase. Omit it for the phase defaults. The phase's own graduation, ranking, and ordering rules always win.
    #[serde(rename = "tokenFilter")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_filter: Option<TokenFilter>,
}

impl MemepoolPageSource {
    pub fn builder() -> MemepoolPageSourceBuilder {
        <MemepoolPageSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MemepoolPageSourceBuilder {
    cursor: Option<String>,
    token_filter: Option<TokenFilter>,
}

impl MemepoolPageSourceBuilder {
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn token_filter(mut self, value: TokenFilter) -> Self {
        self.token_filter = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MemepoolPageSource`].
    pub fn build(self) -> Result<MemepoolPageSource, BuildError> {
        Ok(MemepoolPageSource {
            cursor: self.cursor,
            token_filter: self.token_filter,
        })
    }
}
