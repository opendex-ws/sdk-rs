pub use crate::prelude::*;

/// Payload of a `SCANNER_UPDATE` WebSocket event containing complete scanner-item rows for pairs updated in the subscribed window.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ScannerItemsUpdate {
    /// Complete scanner rows for the pairs that changed, not partial patches.
    pub tokens: Vec<ScannerItem>,
}

impl ScannerItemsUpdate {
    pub fn builder() -> ScannerItemsUpdateBuilder {
        <ScannerItemsUpdateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerItemsUpdateBuilder {
    tokens: Option<Vec<ScannerItem>>,
}

impl ScannerItemsUpdateBuilder {
    pub fn tokens(mut self, value: Vec<ScannerItem>) -> Self {
        self.tokens = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerItemsUpdate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tokens`](ScannerItemsUpdateBuilder::tokens)
    pub fn build(self) -> Result<ScannerItemsUpdate, BuildError> {
        Ok(ScannerItemsUpdate {
            tokens: self
                .tokens
                .ok_or_else(|| BuildError::missing_field("tokens"))?,
        })
    }
}
