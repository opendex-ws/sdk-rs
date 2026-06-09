pub use crate::prelude::*;

/// All four scanner tab results (new, hot, volume, gainers) using default filters.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ScannerPageResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gainers: Option<ScannerResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hot: Option<ScannerResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new: Option<ScannerResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<ScannerResponse>,
}

impl ScannerPageResponse {
    pub fn builder() -> ScannerPageResponseBuilder {
        <ScannerPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerPageResponseBuilder {
    gainers: Option<ScannerResponse>,
    hot: Option<ScannerResponse>,
    new: Option<ScannerResponse>,
    volume: Option<ScannerResponse>,
}

impl ScannerPageResponseBuilder {
    pub fn gainers(mut self, value: ScannerResponse) -> Self {
        self.gainers = Some(value);
        self
    }

    pub fn hot(mut self, value: ScannerResponse) -> Self {
        self.hot = Some(value);
        self
    }

    pub fn new(mut self, value: ScannerResponse) -> Self {
        self.new = Some(value);
        self
    }

    pub fn volume(mut self, value: ScannerResponse) -> Self {
        self.volume = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerPageResponse`].
    pub fn build(self) -> Result<ScannerPageResponse, BuildError> {
        Ok(ScannerPageResponse {
            gainers: self.gainers,
            hot: self.hot,
            new: self.new,
            volume: self.volume,
        })
    }
}
