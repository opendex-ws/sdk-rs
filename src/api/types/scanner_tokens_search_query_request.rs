pub use crate::prelude::*;

/// Query parameters for scanner_tokens_search
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerTokensSearchQueryRequest {
    /// Token name, symbol, token address, or pair address to search for. A blank value does not start a text search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Only return text-search results on this chain. It does not affect `lookup`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Window the returned metrics are measured over. Defaults to `24H`. `lookup` always uses `24H`.
    #[serde(rename = "timeFrame")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_frame: Option<TimeFrame>,
    /// Cursor from a previous page. Omit it for the first page. `lookup` is not paginated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Repeat this parameter to look up exact tokens or pairs, as `lookup=CHAIN:ADDRESS`. Up to 50 are allowed, and it cannot be combined with `query`.
    pub lookup: Vec<Option<String>>,
}

impl ScannerTokensSearchQueryRequest {
    pub fn builder() -> ScannerTokensSearchQueryRequestBuilder {
        <ScannerTokensSearchQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerTokensSearchQueryRequestBuilder {
    query: Option<String>,
    chain: Option<Chain>,
    time_frame: Option<TimeFrame>,
    cursor: Option<String>,
    lookup: Option<Vec<Option<String>>>,
}

impl ScannerTokensSearchQueryRequestBuilder {
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn time_frame(mut self, value: TimeFrame) -> Self {
        self.time_frame = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn lookup(mut self, value: Vec<Option<String>>) -> Self {
        self.lookup = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerTokensSearchQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`lookup`](ScannerTokensSearchQueryRequestBuilder::lookup)
    pub fn build(self) -> Result<ScannerTokensSearchQueryRequest, BuildError> {
        Ok(ScannerTokensSearchQueryRequest {
            query: self.query,
            chain: self.chain,
            time_frame: self.time_frame,
            cursor: self.cursor,
            lookup: self
                .lookup
                .ok_or_else(|| BuildError::missing_field("lookup"))?,
        })
    }
}
