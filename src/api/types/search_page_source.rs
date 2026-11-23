pub use crate::prelude::*;

/// Search criteria for scanner text search or direct token or pair lookup. Use a non-blank `query` or a non-empty `lookup` list; these modes are mutually exclusive.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SearchPageSource {
    /// Only search this chain. Omit it for all. It does not apply to `lookup`, whose entries name their own chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Page to fetch. Omit it for the first page, then send the returned `nextCursor`. Lookup mode is not paginated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Up to 50 tokens to fetch directly, each written as `CHAIN:ADDRESS`. Cannot be combined with `query`. Lookups always use the `24H` timeframe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookup: Option<Vec<String>>,
    /// Text to match against token names and symbols. Over 32 characters it also matches token and pair addresses; over 64 characters it returns nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Window for the metrics on each result. Defaults to `24H`. Lookups always use `24H`.
    #[serde(rename = "timeFrame")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_frame: Option<TimeFrame>,
}

impl SearchPageSource {
    pub fn builder() -> SearchPageSourceBuilder {
        <SearchPageSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SearchPageSourceBuilder {
    chain: Option<Chain>,
    cursor: Option<String>,
    lookup: Option<Vec<String>>,
    query: Option<String>,
    time_frame: Option<TimeFrame>,
}

impl SearchPageSourceBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn lookup(mut self, value: Vec<String>) -> Self {
        self.lookup = Some(value);
        self
    }

    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    pub fn time_frame(mut self, value: TimeFrame) -> Self {
        self.time_frame = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SearchPageSource`].
    pub fn build(self) -> Result<SearchPageSource, BuildError> {
        Ok(SearchPageSource {
            chain: self.chain,
            cursor: self.cursor,
            lookup: self.lookup,
            query: self.query,
            time_frame: self.time_frame,
        })
    }
}
