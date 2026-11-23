pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CustomSignalIntegrationDescriptor {
    pub enabled: bool,
    pub id: String,
    pub name: String,
    /// Integration avatar photo ID. Always present; `null` when no avatar is set.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
}

impl CustomSignalIntegrationDescriptor {
    pub fn builder() -> CustomSignalIntegrationDescriptorBuilder {
        <CustomSignalIntegrationDescriptorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalIntegrationDescriptorBuilder {
    enabled: Option<bool>,
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
}

impl CustomSignalIntegrationDescriptorBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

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

    /// Consumes the builder and constructs a [`CustomSignalIntegrationDescriptor`].
    /// This method will fail if any of the following fields are not set:
    /// - [`enabled`](CustomSignalIntegrationDescriptorBuilder::enabled)
    /// - [`id`](CustomSignalIntegrationDescriptorBuilder::id)
    /// - [`name`](CustomSignalIntegrationDescriptorBuilder::name)
    pub fn build(self) -> Result<CustomSignalIntegrationDescriptor, BuildError> {
        Ok(CustomSignalIntegrationDescriptor {
            enabled: self
                .enabled
                .ok_or_else(|| BuildError::missing_field("enabled"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
        })
    }
}
