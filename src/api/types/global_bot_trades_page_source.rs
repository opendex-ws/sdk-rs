pub use crate::prelude::*;

/// Parameters for filtering and cursor-based pagination of an active or completed global bot trade feed. Filter by chain (SOL and RH) and source type (CALLER, TG, LIST, or WALLET). The limit ranges from 1 to 100 and defaults to 20.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GlobalBotTradesPageSource {
    /// Optional chain filter. Accepted values are SOL and RH. Null or omission applies no chain filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Page to fetch. Omit it to start at the newest. Cursors are not interchangeable between the active and completed feeds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Maximum trades in the page. Defaults to 20 and must be 1 to 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Optional source-family filter. Accepted values are CALLER, TG, LIST, and WALLET. Null or omission applies no source-family filter.
    #[serde(rename = "sourceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_type: Option<CallerSource>,
}

impl GlobalBotTradesPageSource {
    pub fn builder() -> GlobalBotTradesPageSourceBuilder {
        <GlobalBotTradesPageSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GlobalBotTradesPageSourceBuilder {
    chain: Option<Chain>,
    cursor: Option<String>,
    limit: Option<i64>,
    source_type: Option<CallerSource>,
}

impl GlobalBotTradesPageSourceBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn source_type(mut self, value: CallerSource) -> Self {
        self.source_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GlobalBotTradesPageSource`].
    pub fn build(self) -> Result<GlobalBotTradesPageSource, BuildError> {
        Ok(GlobalBotTradesPageSource {
            chain: self.chain,
            cursor: self.cursor,
            limit: self.limit,
            source_type: self.source_type,
        })
    }
}
