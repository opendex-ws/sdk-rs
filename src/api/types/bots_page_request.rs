pub use crate::prelude::*;

/// Optional request parameters for the authenticated bots page. Use `sources` to configure filters and pagination; omit it to use the default queries without suppressing any page section.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotsPageRequest {
    /// Settings for each bots-page section. Every section still loads when you omit its entry, so this only sets filters, limits, and cursors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<BotsPageSources>,
}

impl BotsPageRequest {
    pub fn builder() -> BotsPageRequestBuilder {
        <BotsPageRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsPageRequestBuilder {
    sources: Option<BotsPageSources>,
}

impl BotsPageRequestBuilder {
    pub fn sources(mut self, value: BotsPageSources) -> Self {
        self.sources = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotsPageRequest`].
    pub fn build(self) -> Result<BotsPageRequest, BuildError> {
        Ok(BotsPageRequest {
            sources: self.sources,
        })
    }
}
