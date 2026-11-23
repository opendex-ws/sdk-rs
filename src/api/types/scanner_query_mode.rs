pub use crate::prelude::*;

/// Text-based scanner search criteria with a required query and optional chain and metric-window filters.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerQueryMode {
    /// Optional chain restriction for text search. Accepted values are `SOL` and `RH`; `null` or omission searches across all supported chains.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<Chain>,
    /// Text used to search for a token name, symbol, token address, or pair address.
    pub query: String,
    /// Optional metric window for query results. Accepted values are `5M`, `1H`, `6H`, and `24H`; `null` or omission uses the `24H` window.
    #[serde(rename = "timeFrame")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_frame: Option<TimeFrame>,
}

impl ScannerQueryMode {
    pub fn builder() -> ScannerQueryModeBuilder {
        <ScannerQueryModeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerQueryModeBuilder {
    chain: Option<Chain>,
    query: Option<String>,
    time_frame: Option<TimeFrame>,
}

impl ScannerQueryModeBuilder {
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

    /// Consumes the builder and constructs a [`ScannerQueryMode`].
    /// This method will fail if any of the following fields are not set:
    /// - [`query`](ScannerQueryModeBuilder::query)
    pub fn build(self) -> Result<ScannerQueryMode, BuildError> {
        Ok(ScannerQueryMode {
            chain: self.chain,
            query: self
                .query
                .ok_or_else(|| BuildError::missing_field("query"))?,
            time_frame: self.time_frame,
        })
    }
}
