pub use crate::prelude::*;

/// Requests scanner items by one or more token or trading-pair addresses.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct ScannerLookupMode {
    /// Addresses to look up; each entry identifies a chain and a token or trading-pair address.
    pub lookup: Vec<ScannerLookupKey>,
}

impl ScannerLookupMode {
    pub fn builder() -> ScannerLookupModeBuilder {
        <ScannerLookupModeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerLookupModeBuilder {
    lookup: Option<Vec<ScannerLookupKey>>,
}

impl ScannerLookupModeBuilder {
    pub fn lookup(mut self, value: Vec<ScannerLookupKey>) -> Self {
        self.lookup = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerLookupMode`].
    /// This method will fail if any of the following fields are not set:
    /// - [`lookup`](ScannerLookupModeBuilder::lookup)
    pub fn build(self) -> Result<ScannerLookupMode, BuildError> {
        Ok(ScannerLookupMode {
            lookup: self
                .lookup
                .ok_or_else(|| BuildError::missing_field("lookup"))?,
        })
    }
}
