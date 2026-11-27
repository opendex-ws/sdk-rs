pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MarketplacePublicationRequest {
    /// Optional marketplace description. The publication always uses the
    /// current list name as its title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl MarketplacePublicationRequest {
    pub fn builder() -> MarketplacePublicationRequestBuilder {
        <MarketplacePublicationRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplacePublicationRequestBuilder {
    description: Option<String>,
}

impl MarketplacePublicationRequestBuilder {
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MarketplacePublicationRequest`].
    pub fn build(self) -> Result<MarketplacePublicationRequest, BuildError> {
        Ok(MarketplacePublicationRequest {
            description: self.description,
        })
    }
}

