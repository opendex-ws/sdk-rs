pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotIntegrationCallerIdentity {
    pub id: String,
    pub name: String,
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
}

impl BotIntegrationCallerIdentity {
    pub fn builder() -> BotIntegrationCallerIdentityBuilder {
        <BotIntegrationCallerIdentityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotIntegrationCallerIdentityBuilder {
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
}

impl BotIntegrationCallerIdentityBuilder {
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

    /// Consumes the builder and constructs a [`BotIntegrationCallerIdentity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](BotIntegrationCallerIdentityBuilder::id)
    /// - [`name`](BotIntegrationCallerIdentityBuilder::name)
    pub fn build(self) -> Result<BotIntegrationCallerIdentity, BuildError> {
        Ok(BotIntegrationCallerIdentity {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
        })
    }
}
