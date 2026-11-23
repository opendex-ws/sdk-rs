pub use crate::prelude::*;

/// Configuration for the `new`, `topGainers`, `topVolume`, and `trending` scanner tabs.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ScannerPageSources {
    /// Settings for the `new` tab, which always loads. Omit it for the tab default of token age, newest first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new: Option<ScannerPageSource>,
    /// Settings for the `topGainers` tab, which always loads. Omit it for the tab default of 24-hour price change, highest first.
    #[serde(rename = "topGainers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_gainers: Option<ScannerPageSource>,
    /// Settings for the `topVolume` tab, which always loads. Omit it for the tab default of 24-hour volume, highest first.
    #[serde(rename = "topVolume")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_volume: Option<ScannerPageSource>,
    /// Settings for the `trending` tab, which always loads. Omit it for the tab default of 24-hour trending score, highest first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trending: Option<ScannerPageSource>,
}

impl ScannerPageSources {
    pub fn builder() -> ScannerPageSourcesBuilder {
        <ScannerPageSourcesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerPageSourcesBuilder {
    new: Option<ScannerPageSource>,
    top_gainers: Option<ScannerPageSource>,
    top_volume: Option<ScannerPageSource>,
    trending: Option<ScannerPageSource>,
}

impl ScannerPageSourcesBuilder {
    pub fn new(mut self, value: ScannerPageSource) -> Self {
        self.new = Some(value);
        self
    }

    pub fn top_gainers(mut self, value: ScannerPageSource) -> Self {
        self.top_gainers = Some(value);
        self
    }

    pub fn top_volume(mut self, value: ScannerPageSource) -> Self {
        self.top_volume = Some(value);
        self
    }

    pub fn trending(mut self, value: ScannerPageSource) -> Self {
        self.trending = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerPageSources`].
    pub fn build(self) -> Result<ScannerPageSources, BuildError> {
        Ok(ScannerPageSources {
            new: self.new,
            top_gainers: self.top_gainers,
            top_volume: self.top_volume,
            trending: self.trending,
        })
    }
}
