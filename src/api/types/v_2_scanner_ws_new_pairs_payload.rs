pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct V2ScannerWsNewPairsPayload {
    #[serde(rename = "newPairs")]
    #[serde(default)]
    pub new_pairs: Vec<ScannerPairResponse>,
}

impl V2ScannerWsNewPairsPayload {
    pub fn builder() -> V2ScannerWsNewPairsPayloadBuilder {
        <V2ScannerWsNewPairsPayloadBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct V2ScannerWsNewPairsPayloadBuilder {
    new_pairs: Option<Vec<ScannerPairResponse>>,
}

impl V2ScannerWsNewPairsPayloadBuilder {
    pub fn new_pairs(mut self, value: Vec<ScannerPairResponse>) -> Self {
        self.new_pairs = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`V2ScannerWsNewPairsPayload`].
    /// This method will fail if any of the following fields are not set:
    /// - [`new_pairs`](V2ScannerWsNewPairsPayloadBuilder::new_pairs)
    pub fn build(self) -> Result<V2ScannerWsNewPairsPayload, BuildError> {
        Ok(V2ScannerWsNewPairsPayload {
            new_pairs: self
                .new_pairs
                .ok_or_else(|| BuildError::missing_field("new_pairs"))?,
        })
    }
}
