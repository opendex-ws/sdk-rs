pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotIntegrationIdentity {
    pub id: String,
    pub name: String,
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
}

impl BotIntegrationIdentity {
    pub fn builder() -> BotIntegrationIdentityBuilder {
        <BotIntegrationIdentityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotIntegrationIdentityBuilder {
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
}

impl BotIntegrationIdentityBuilder {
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

    /// Consumes the builder and constructs a [`BotIntegrationIdentity`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](BotIntegrationIdentityBuilder::id)
    /// - [`name`](BotIntegrationIdentityBuilder::name)
    pub fn build(self) -> Result<BotIntegrationIdentity, BuildError> {
        Ok(BotIntegrationIdentity {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
        })
    }
}
