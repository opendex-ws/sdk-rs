pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MetricPoolIdentity {
    #[serde(rename = "configurationHash")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configuration_hash: Option<String>,
    pub extensions: Vec<ComponentIdentity>,
    pub generation: String,
    #[serde(rename = "priceProvider")]
    pub price_provider: Address,
}

impl MetricPoolIdentity {
    pub fn builder() -> MetricPoolIdentityBuilder {
        <MetricPoolIdentityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MetricPoolIdentityBuilder {
    configuration_hash: Option<String>,
    extensions: Option<Vec<ComponentIdentity>>,
    generation: Option<String>,
    price_provider: Option<Address>,
}

impl MetricPoolIdentityBuilder {
    pub fn configuration_hash(mut self, value: impl Into<String>) -> Self {
        self.configuration_hash = Some(value.into());
        self
    }

    pub fn extensions(mut self, value: Vec<ComponentIdentity>) -> Self {
        self.extensions = Some(value);
        self
    }

    pub fn generation(mut self, value: impl Into<String>) -> Self {
        self.generation = Some(value.into());
        self
    }

    pub fn price_provider(mut self, value: Address) -> Self {
        self.price_provider = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MetricPoolIdentity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`extensions`](MetricPoolIdentityBuilder::extensions)
    /// - [`generation`](MetricPoolIdentityBuilder::generation)
    /// - [`price_provider`](MetricPoolIdentityBuilder::price_provider)
    pub fn build(self) -> Result<MetricPoolIdentity, BuildError> {
        Ok(MetricPoolIdentity {
            configuration_hash: self.configuration_hash,
            extensions: self
                .extensions
                .ok_or_else(|| BuildError::missing_field("extensions"))?,
            generation: self
                .generation
                .ok_or_else(|| BuildError::missing_field("generation"))?,
            price_provider: self
                .price_provider
                .ok_or_else(|| BuildError::missing_field("price_provider"))?,
        })
    }
}
