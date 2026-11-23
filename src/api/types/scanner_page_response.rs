pub use crate::prelude::*;

/// Combined scanner response with independent results for the new, trending, `topVolume`, and `topGainers` categories. A category is `null` when its query fails; inspect meta.sourceFailures for the failure reason and retryability.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ScannerPageResponse {
    /// Response metadata, including failures reported separately for individual scanner sources. Use it to distinguish source-specific failures from a successful response with missing category pages.
    pub meta: PageMeta,
    /// New tab results, or `null` when the tab fails. Defaults to token age, newest first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new: Option<ScannerListResponse>,
    /// Top-gainers tab results, or `null` when the tab fails. Defaults to 24-hour price change, highest first.
    #[serde(rename = "topGainers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_gainers: Option<ScannerListResponse>,
    /// Top-volume tab results, or `null` when the tab fails. Defaults to 24-hour volume, highest first.
    #[serde(rename = "topVolume")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_volume: Option<ScannerListResponse>,
    /// Trending tab results, or `null` when the tab fails. Defaults to trending score over 24 hours, highest first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trending: Option<ScannerListResponse>,
}

impl ScannerPageResponse {
    pub fn builder() -> ScannerPageResponseBuilder {
        <ScannerPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerPageResponseBuilder {
    meta: Option<PageMeta>,
    new: Option<ScannerListResponse>,
    top_gainers: Option<ScannerListResponse>,
    top_volume: Option<ScannerListResponse>,
    trending: Option<ScannerListResponse>,
}

impl ScannerPageResponseBuilder {
    pub fn meta(mut self, value: PageMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn new(mut self, value: ScannerListResponse) -> Self {
        self.new = Some(value);
        self
    }

    pub fn top_gainers(mut self, value: ScannerListResponse) -> Self {
        self.top_gainers = Some(value);
        self
    }

    pub fn top_volume(mut self, value: ScannerListResponse) -> Self {
        self.top_volume = Some(value);
        self
    }

    pub fn trending(mut self, value: ScannerListResponse) -> Self {
        self.trending = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerPageResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`meta`](ScannerPageResponseBuilder::meta)
    pub fn build(self) -> Result<ScannerPageResponse, BuildError> {
        Ok(ScannerPageResponse {
            meta: self.meta.ok_or_else(|| BuildError::missing_field("meta"))?,
            new: self.new,
            top_gainers: self.top_gainers,
            top_volume: self.top_volume,
            trending: self.trending,
        })
    }
}
