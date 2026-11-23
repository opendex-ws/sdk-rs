pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BotSourceIdentityThree {
    pub id: String,
    pub name: String,
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    pub r#type: BotSourceIdentityThreeType,
}

impl BotSourceIdentityThree {
    pub fn builder() -> BotSourceIdentityThreeBuilder {
        <BotSourceIdentityThreeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotSourceIdentityThreeBuilder {
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
    r#type: Option<BotSourceIdentityThreeType>,
}

impl BotSourceIdentityThreeBuilder {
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

    pub fn r#type(mut self, value: BotSourceIdentityThreeType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotSourceIdentityThree`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](BotSourceIdentityThreeBuilder::id)
    /// - [`name`](BotSourceIdentityThreeBuilder::name)
    /// - [`r#type`](BotSourceIdentityThreeBuilder::r#type)
    pub fn build(self) -> Result<BotSourceIdentityThree, BuildError> {
        Ok(BotSourceIdentityThree {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
