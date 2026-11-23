pub use crate::prelude::*;

/// Optional settings for the four scanner sections: `new`, `trending`, `topVolume`, and `topGainers`. Omitted or `null` section settings use that section’s defaults; no section is disabled.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ScannerPageRequest {
    /// Settings for the four scanner tabs. Each tab still loads when you omit its entry, so this only sets ranking, timeframe, filter, and cursor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<ScannerPageSources>,
}

impl ScannerPageRequest {
    pub fn builder() -> ScannerPageRequestBuilder {
        <ScannerPageRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerPageRequestBuilder {
    sources: Option<ScannerPageSources>,
}

impl ScannerPageRequestBuilder {
    pub fn sources(mut self, value: ScannerPageSources) -> Self {
        self.sources = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerPageRequest`].
    pub fn build(self) -> Result<ScannerPageRequest, BuildError> {
        Ok(ScannerPageRequest {
            sources: self.sources,
        })
    }
}
