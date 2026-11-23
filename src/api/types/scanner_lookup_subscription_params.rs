pub use crate::prelude::*;

/// Parameters for a live scanner subscription using either a text query or explicit token or pair lookup, with optional pagination cursors.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerLookupSubscriptionParams {
    /// Optional chain restriction for text search. Accepted values are `SOL` and `RH`; `null` or omission searches across all supported chains.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Text used to search for a token name, symbol, token address, or pair address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Optional metric window for query results. Accepted values are `5M`, `1H`, `6H`, and `24H`; `null` or omission uses the `24H` window.
    #[serde(rename = "timeFrame")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_frame: Option<TimeFrame>,
    /// Addresses to look up; each entry identifies a chain and a token or trading-pair address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lookup: Option<Vec<ScannerLookupKey>>,
    /// Opaque cursor identifying the final page in the selected scanner search or lookup. Omitted or `null` means there is no fixed end and the live window starts at page 1; when supplied, it must be a valid, nonzero cursor for that search or lookup. With `startCursor`, it defines an inclusive range of up to 25 pages.
    #[serde(rename = "endCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_cursor: Option<String>,
    /// Opaque cursor identifying the first page in a fixed scanner subscription range. Omitted or `null` means there is no fixed start; when supplied, `endCursor` is required. The cursor must be valid, nonzero, and match the selected search or lookup; its page cannot follow `endCursor`, and the inclusive range may span at most 25 pages.
    #[serde(rename = "startCursor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_cursor: Option<String>,
}

impl ScannerLookupSubscriptionParams {
    pub fn builder() -> ScannerLookupSubscriptionParamsBuilder {
        <ScannerLookupSubscriptionParamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerLookupSubscriptionParamsBuilder {
    chain: Option<Chain>,
    query: Option<String>,
    time_frame: Option<TimeFrame>,
    lookup: Option<Vec<ScannerLookupKey>>,
    end_cursor: Option<String>,
    start_cursor: Option<String>,
}

impl ScannerLookupSubscriptionParamsBuilder {
    pub fn chain(mut self, value: Chain) -> Self {
        self.chain = Some(value);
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

    pub fn lookup(mut self, value: Vec<ScannerLookupKey>) -> Self {
        self.lookup = Some(value);
        self
    }

    pub fn end_cursor(mut self, value: impl Into<String>) -> Self {
        self.end_cursor = Some(value.into());
        self
    }

    pub fn start_cursor(mut self, value: impl Into<String>) -> Self {
        self.start_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ScannerLookupSubscriptionParams`].
    pub fn build(self) -> Result<ScannerLookupSubscriptionParams, BuildError> {
        Ok(ScannerLookupSubscriptionParams {
            chain: self.chain,
            query: self.query,
            time_frame: self.time_frame,
            lookup: self.lookup,
            end_cursor: self.end_cursor,
            start_cursor: self.start_cursor,
        })
    }
}
