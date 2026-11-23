pub use crate::prelude::*;

/// Optional request configuring query parameters for terminal page data sources. Unknown properties are rejected.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TerminalPageRequest {
    /// Settings for each terminal-page section. Every section still loads when you omit its entry, so this only sets filters and cursors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<TerminalPageSources>,
}

impl TerminalPageRequest {
    pub fn builder() -> TerminalPageRequestBuilder {
        <TerminalPageRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TerminalPageRequestBuilder {
    sources: Option<TerminalPageSources>,
}

impl TerminalPageRequestBuilder {
    pub fn sources(mut self, value: TerminalPageSources) -> Self {
        self.sources = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TerminalPageRequest`].
    pub fn build(self) -> Result<TerminalPageRequest, BuildError> {
        Ok(TerminalPageRequest {
            sources: self.sources,
        })
    }
}
