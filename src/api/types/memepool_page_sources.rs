pub use crate::prelude::*;

/// Independent page-source settings for the new, graduating, and graduated memepool phases. Each phase is requested even when its setting is omitted or `null`; provide a phase-specific cursor or token filter to customize it, otherwise the phase uses server defaults.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MemepoolPageSources {
    /// Cursor and filter for the graduated phase. It still loads when omitted, defaulting to launchpad tokens under 24 hours old that have graduated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graduated: Option<MemepoolPageSource>,
    /// Cursor and filter for the graduating phase. It still loads when omitted, defaulting to launchpad tokens under 24 hours old with recent hourly activity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graduating: Option<MemepoolPageSource>,
    /// Cursor and filter for the new-token phase. It still loads when omitted, defaulting to tokens from supported launchpads, newest first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new: Option<MemepoolPageSource>,
}

impl MemepoolPageSources {
    pub fn builder() -> MemepoolPageSourcesBuilder {
        <MemepoolPageSourcesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MemepoolPageSourcesBuilder {
    graduated: Option<MemepoolPageSource>,
    graduating: Option<MemepoolPageSource>,
    new: Option<MemepoolPageSource>,
}

impl MemepoolPageSourcesBuilder {
    pub fn graduated(mut self, value: MemepoolPageSource) -> Self {
        self.graduated = Some(value);
        self
    }

    pub fn graduating(mut self, value: MemepoolPageSource) -> Self {
        self.graduating = Some(value);
        self
    }

    pub fn new(mut self, value: MemepoolPageSource) -> Self {
        self.new = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MemepoolPageSources`].
    pub fn build(self) -> Result<MemepoolPageSources, BuildError> {
        Ok(MemepoolPageSources {
            graduated: self.graduated,
            graduating: self.graduating,
            new: self.new,
        })
    }
}
