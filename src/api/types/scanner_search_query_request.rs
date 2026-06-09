pub use crate::prelude::*;

/// Query parameters for scanner_search
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerSearchQueryRequest {
    #[serde(default)]
    pub q: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chain: Option<SupportedChainName>,
    #[serde(rename = "timeFrame")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_frame: Option<TimeFrame>,
}

impl ScannerSearchQueryRequest {
    pub fn builder() -> ScannerSearchQueryRequestBuilder {
        <ScannerSearchQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerSearchQueryRequestBuilder {
    q: Option<String>,
    chain: Option<SupportedChainName>,
    time_frame: Option<TimeFrame>,
}

impl ScannerSearchQueryRequestBuilder {
    pub fn q(mut self, value: impl Into<String>) -> Self {
        self.q = Some(value.into());
        self
    }

    pub fn chain(mut self, value: SupportedChainName) -> Self {
        self.chain = Some(value);
        self
    }

    pub fn time_frame(mut self, value: TimeFrame) -> Self {
        self.time_frame = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerSearchQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`q`](ScannerSearchQueryRequestBuilder::q)
    pub fn build(self) -> Result<ScannerSearchQueryRequest, BuildError> {
        Ok(ScannerSearchQueryRequest {
            q: self.q.ok_or_else(|| BuildError::missing_field("q"))?,
            chain: self.chain,
            time_frame: self.time_frame,
        })
    }
}
