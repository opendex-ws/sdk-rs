pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistSourceIdentityOne {
    /// Caller identifier (`caller_id`) for the CALLER source, returned as a string.
    pub id: String,
    /// Display name of the caller source.
    pub name: String,
    /// Identifier of the caller source's avatar photo, when available. The response always includes this property and sets it to `null` when no photo is available.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    /// Identifies this object as a caller source; always `CALLER`.
    pub r#type: WatchlistSourceIdentityOneType,
}

impl WatchlistSourceIdentityOne {
    pub fn builder() -> WatchlistSourceIdentityOneBuilder {
        <WatchlistSourceIdentityOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourceIdentityOneBuilder {
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
    r#type: Option<WatchlistSourceIdentityOneType>,
}

impl WatchlistSourceIdentityOneBuilder {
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

    pub fn r#type(mut self, value: WatchlistSourceIdentityOneType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourceIdentityOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](WatchlistSourceIdentityOneBuilder::id)
    /// - [`name`](WatchlistSourceIdentityOneBuilder::name)
    /// - [`r#type`](WatchlistSourceIdentityOneBuilder::r#type)
    pub fn build(self) -> Result<WatchlistSourceIdentityOne, BuildError> {
        Ok(WatchlistSourceIdentityOne {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
