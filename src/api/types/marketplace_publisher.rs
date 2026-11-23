pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MarketplacePublisher {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
}

impl MarketplacePublisher {
    pub fn builder() -> MarketplacePublisherBuilder {
        <MarketplacePublisherBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketplacePublisherBuilder {
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
}

impl MarketplacePublisherBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn photo_id(mut self, value: impl Into<String>) -> Self {
        self.photo_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MarketplacePublisher`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](MarketplacePublisherBuilder::id)
    pub fn build(self) -> Result<MarketplacePublisher, BuildError> {
        Ok(MarketplacePublisher {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name,
            photo_id: self.photo_id,
        })
    }
}
