pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistSourceIdentityThree {
    /// UUID identifying the list source, represented as a string.
    pub id: String,
    /// Display name of the list source.
    pub name: String,
    /// Identifier of the list source's avatar or photo, when available. The response always includes this property and sets it to `null` when no photo is available.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    /// Identifies this object as a list source; always `LIST`.
    pub r#type: WatchlistSourceIdentityThreeType,
}

impl WatchlistSourceIdentityThree {
    pub fn builder() -> WatchlistSourceIdentityThreeBuilder {
        <WatchlistSourceIdentityThreeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourceIdentityThreeBuilder {
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
    r#type: Option<WatchlistSourceIdentityThreeType>,
}

impl WatchlistSourceIdentityThreeBuilder {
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

    pub fn r#type(mut self, value: WatchlistSourceIdentityThreeType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourceIdentityThree`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](WatchlistSourceIdentityThreeBuilder::id)
    /// - [`name`](WatchlistSourceIdentityThreeBuilder::name)
    /// - [`r#type`](WatchlistSourceIdentityThreeBuilder::r#type)
    pub fn build(self) -> Result<WatchlistSourceIdentityThree, BuildError> {
        Ok(WatchlistSourceIdentityThree {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
