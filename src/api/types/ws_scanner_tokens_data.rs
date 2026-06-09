pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsScannerTokensData {
    #[serde(default)]
    pub results: V2ScannerWsTokensPayload,
}

impl WsScannerTokensData {
    pub fn builder() -> WsScannerTokensDataBuilder {
        <WsScannerTokensDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsScannerTokensDataBuilder {
    results: Option<V2ScannerWsTokensPayload>,
}

impl WsScannerTokensDataBuilder {
    pub fn results(mut self, value: V2ScannerWsTokensPayload) -> Self {
        self.results = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsScannerTokensData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`results`](WsScannerTokensDataBuilder::results)
    pub fn build(self) -> Result<WsScannerTokensData, BuildError> {
        Ok(WsScannerTokensData {
            results: self
                .results
                .ok_or_else(|| BuildError::missing_field("results"))?,
        })
    }
}
