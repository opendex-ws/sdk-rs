pub use crate::prelude::*;

/// All three memepool (bonding-curve trenches) phases.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MemepoolPageResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graduated: Option<ScannerResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graduating: Option<ScannerResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new: Option<ScannerResponse>,
}

impl MemepoolPageResponse {
    pub fn builder() -> MemepoolPageResponseBuilder {
        <MemepoolPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MemepoolPageResponseBuilder {
    graduated: Option<ScannerResponse>,
    graduating: Option<ScannerResponse>,
    new: Option<ScannerResponse>,
}

impl MemepoolPageResponseBuilder {
    pub fn graduated(mut self, value: ScannerResponse) -> Self {
        self.graduated = Some(value);
        self
    }

    pub fn graduating(mut self, value: ScannerResponse) -> Self {
        self.graduating = Some(value);
        self
    }

    pub fn new(mut self, value: ScannerResponse) -> Self {
        self.new = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MemepoolPageResponse`].
    pub fn build(self) -> Result<MemepoolPageResponse, BuildError> {
        Ok(MemepoolPageResponse {
            graduated: self.graduated,
            graduating: self.graduating,
            new: self.new,
        })
    }
}
