pub use crate::prelude::*;

/// Active source descriptors for the `new`, `trending`, `topVolume`, and `topGainers` scanner views.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScannerPageSourceStates {
    /// Active source descriptor for the `new` scanner view. If omitted or `null`, no source descriptor is active; a preparation failure, when available, is reported as `sourceFailures.new`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new: Option<PageSourceDescriptor>,
    /// Active source descriptor for the `topGainers` scanner view. If omitted or `null`, no source descriptor is active; a preparation failure, when available, is reported as `sourceFailures.topGainers`.
    #[serde(rename = "topGainers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_gainers: Option<PageSourceDescriptor>,
    /// Active source descriptor for the `topVolume` scanner view. If omitted or `null`, no source descriptor is active; a preparation failure, when available, is reported as `sourceFailures.topVolume`.
    #[serde(rename = "topVolume")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_volume: Option<PageSourceDescriptor>,
    /// Active source descriptor for the `trending` scanner view. If omitted or `null`, no source descriptor is active; a preparation failure, when available, is reported as `sourceFailures.trending`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trending: Option<PageSourceDescriptor>,
}

impl ScannerPageSourceStates {
    pub fn builder() -> ScannerPageSourceStatesBuilder {
        <ScannerPageSourceStatesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScannerPageSourceStatesBuilder {
    new: Option<PageSourceDescriptor>,
    top_gainers: Option<PageSourceDescriptor>,
    top_volume: Option<PageSourceDescriptor>,
    trending: Option<PageSourceDescriptor>,
}

impl ScannerPageSourceStatesBuilder {
    pub fn new(mut self, value: PageSourceDescriptor) -> Self {
        self.new = Some(value);
        self
    }

    pub fn top_gainers(mut self, value: PageSourceDescriptor) -> Self {
        self.top_gainers = Some(value);
        self
    }

    pub fn top_volume(mut self, value: PageSourceDescriptor) -> Self {
        self.top_volume = Some(value);
        self
    }

    pub fn trending(mut self, value: PageSourceDescriptor) -> Self {
        self.trending = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScannerPageSourceStates`].
    pub fn build(self) -> Result<ScannerPageSourceStates, BuildError> {
        Ok(ScannerPageSourceStates {
            new: self.new,
            top_gainers: self.top_gainers,
            top_volume: self.top_volume,
            trending: self.trending,
        })
    }
}
