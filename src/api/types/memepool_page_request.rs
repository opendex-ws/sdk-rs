pub use crate::prelude::*;

/// Options for retrieving the graduated, graduating, and new memepool sections.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MemepoolPageRequest {
    /// Optional source options for the graduated, graduating, and new memepool sections. Specify options for each section as needed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<MemepoolPageSources>,
}

impl MemepoolPageRequest {
    pub fn builder() -> MemepoolPageRequestBuilder {
        <MemepoolPageRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MemepoolPageRequestBuilder {
    sources: Option<MemepoolPageSources>,
}

impl MemepoolPageRequestBuilder {
    pub fn sources(mut self, value: MemepoolPageSources) -> Self {
        self.sources = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MemepoolPageRequest`].
    pub fn build(self) -> Result<MemepoolPageRequest, BuildError> {
        Ok(MemepoolPageRequest {
            sources: self.sources,
        })
    }
}
