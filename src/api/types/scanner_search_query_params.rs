pub use crate::prelude::*;

/// Optional parameters for scanner token or pair text searches and direct address lookups, including chain and metrics-timeframe filters and an opaque pagination cursor.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerSearchQueryParams {
    /// Optional chain restriction for text searches. Accepted values are `SOL` and `RH`; `null` means no chain restriction. Ignored for lookup requests, which use the chain in each lookup key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Opaque continuation cursor from a prior text-search response. Omit it for the first page; use the returned cursor with the same search parameters to request another page. Cursors are not used for direct lookup results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Repeatable direct-lookup keys in `CHAIN:ADDRESS` format, using `SOL` and `RH`; send no more than 50 keys. Do not combine `lookup` with a non-empty `query`. Invalid formats or unsupported chains, and more than 50 keys, return HTTP 400. Lookup mode ignores `chain` and `timeFrame`, always uses `24H` metrics, returns results in one response, and does not paginate or provide a next cursor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookup: Option<Vec<String>>,
    /// Optional token name, symbol, token address, or pair address text query. Leading and trailing whitespace is removed; a missing or whitespace-only value with no `lookup` keys returns an empty page, and a non-empty value cannot be combined with `lookup`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Time frame for metrics in text-search results. Accepted values are `5M`, `1H`, `6H`, and `24H`; omitted or `null` defaults to `24H`. Ignored for lookup requests, which always use `24H`.
    #[serde(rename = "timeFrame")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_frame: Option<TimeFrame>,
}

impl ScannerSearchQueryParams {
    pub fn builder() -> ScannerSearchQueryParamsBuilder {
        <ScannerSearchQueryParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerSearchQueryParamsBuilder {
    chain: Option<Chain>,
    cursor: Option<String>,
    lookup: Option<Vec<String>>,
    query: Option<String>,
    time_frame: Option<TimeFrame>,
}

impl ScannerSearchQueryParamsBuilder {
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

    /// Consumes the builder and constructs a [`ScannerSearchQueryParams`].
    pub fn build(self) -> Result<ScannerSearchQueryParams, BuildError> {
        Ok(ScannerSearchQueryParams {
            chain: self.chain,
            cursor: self.cursor,
            lookup: self.lookup,
            query: self.query,
            time_frame: self.time_frame,
        })
    }
}
