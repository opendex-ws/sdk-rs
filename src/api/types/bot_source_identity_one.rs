pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BotSourceIdentityOne {
    pub id: String,
    pub name: String,
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    pub r#type: BotSourceIdentityOneType,
}

impl BotSourceIdentityOne {
    pub fn builder() -> BotSourceIdentityOneBuilder {
        <BotSourceIdentityOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotSourceIdentityOneBuilder {
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
    r#type: Option<BotSourceIdentityOneType>,
}

impl BotSourceIdentityOneBuilder {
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

    pub fn r#type(mut self, value: BotSourceIdentityOneType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotSourceIdentityOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](BotSourceIdentityOneBuilder::id)
    /// - [`name`](BotSourceIdentityOneBuilder::name)
    /// - [`r#type`](BotSourceIdentityOneBuilder::r#type)
    pub fn build(self) -> Result<BotSourceIdentityOne, BuildError> {
        Ok(BotSourceIdentityOne {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
