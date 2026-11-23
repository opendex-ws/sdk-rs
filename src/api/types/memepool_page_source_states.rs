pub use crate::prelude::*;

/// Source descriptors for the `new`, `graduating`, and `graduated` memepool page sections.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MemepoolPageSourceStates {
    /// Descriptor for the memepool `graduated` source, including the scanner-trenches window for the `graduated` phase. It is normally present in a successful `page:memepool` subscription; if activation fails, this property is omitted and the corresponding `sourceFailures` entry identifies the failure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graduated: Option<PageSourceDescriptor>,
    /// Resolved source descriptor for the memepool `graduating` phase. It is omitted or `null` when no source is available. If source preparation fails, `sourceFailures.graduating` records the reason and whether the failure is retryable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graduating: Option<PageSourceDescriptor>,
    /// Resolved source descriptor for the memepool `new` phase. The source remains enabled with default configuration when `sources.new` is omitted. If activation fails, this property is omitted or `null`, and `sourceFailures.new` records the reason and whether the failure is retryable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new: Option<PageSourceDescriptor>,
}

impl MemepoolPageSourceStates {
    pub fn builder() -> MemepoolPageSourceStatesBuilder {
        <MemepoolPageSourceStatesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MemepoolPageSourceStatesBuilder {
    graduated: Option<PageSourceDescriptor>,
    graduating: Option<PageSourceDescriptor>,
    new: Option<PageSourceDescriptor>,
}

impl MemepoolPageSourceStatesBuilder {
    pub fn graduated(mut self, value: PageSourceDescriptor) -> Self {
        self.graduated = Some(value);
        self
    }

    pub fn graduating(mut self, value: PageSourceDescriptor) -> Self {
        self.graduating = Some(value);
        self
    }

    pub fn new(mut self, value: PageSourceDescriptor) -> Self {
        self.new = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MemepoolPageSourceStates`].
    pub fn build(self) -> Result<MemepoolPageSourceStates, BuildError> {
        Ok(MemepoolPageSourceStates {
            graduated: self.graduated,
            graduating: self.graduating,
            new: self.new,
        })
    }
}
