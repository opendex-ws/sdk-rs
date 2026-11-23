pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct IntegrationSourceIdentity {
    /// UUID of the caller in the custom integration.
    pub id: String,
    /// UUID of the custom integration.
    #[serde(rename = "integrationId")]
    pub integration_id: String,
    /// Current name of the custom integration.
    #[serde(rename = "integrationName")]
    pub integration_name: String,
    /// Avatar photo ID for the integration, or `null` when it has no avatar.
    #[serde(rename = "integrationPhotoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_photo_id: Option<String>,
    /// Caller name supplied by the integration.
    pub name: String,
    /// Avatar photo ID for the caller, or `null` when it has no avatar.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
}

impl IntegrationSourceIdentity {
    pub fn builder() -> IntegrationSourceIdentityBuilder {
        <IntegrationSourceIdentityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct IntegrationSourceIdentityBuilder {
    id: Option<String>,
    integration_id: Option<String>,
    integration_name: Option<String>,
    integration_photo_id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
}

impl IntegrationSourceIdentityBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn integration_id(mut self, value: impl Into<String>) -> Self {
        self.integration_id = Some(value.into());
        self
    }

    pub fn integration_name(mut self, value: impl Into<String>) -> Self {
        self.integration_name = Some(value.into());
        self
    }

    pub fn integration_photo_id(mut self, value: impl Into<String>) -> Self {
        self.integration_photo_id = Some(value.into());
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

    /// Consumes the builder and constructs a [`IntegrationSourceIdentity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](IntegrationSourceIdentityBuilder::id)
    /// - [`integration_id`](IntegrationSourceIdentityBuilder::integration_id)
    /// - [`integration_name`](IntegrationSourceIdentityBuilder::integration_name)
    /// - [`name`](IntegrationSourceIdentityBuilder::name)
    pub fn build(self) -> Result<IntegrationSourceIdentity, BuildError> {
        Ok(IntegrationSourceIdentity {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            integration_id: self
                .integration_id
                .ok_or_else(|| BuildError::missing_field("integration_id"))?,
            integration_name: self
                .integration_name
                .ok_or_else(|| BuildError::missing_field("integration_name"))?,
            integration_photo_id: self.integration_photo_id,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
        })
    }
}
