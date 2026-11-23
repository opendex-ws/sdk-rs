pub use crate::prelude::*;

/// Telegram connection source entry used in the autobot source picker. It includes the entry identifier and display name and may include a photo identifier.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SourceTgConnectionEntry {
    /// Unique identifier of the Telegram connection source entry.
    pub id: String,
    /// Display name of the Telegram connection source entry.
    pub name: String,
    /// Identifier of the chat photo, if there is one. Fetch it from `GET /v2/avatar/{photoId}`.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
}

impl SourceTgConnectionEntry {
    pub fn builder() -> SourceTgConnectionEntryBuilder {
        <SourceTgConnectionEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SourceTgConnectionEntryBuilder {
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
}

impl SourceTgConnectionEntryBuilder {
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

    /// Consumes the builder and constructs a [`SourceTgConnectionEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](SourceTgConnectionEntryBuilder::id)
    /// - [`name`](SourceTgConnectionEntryBuilder::name)
    pub fn build(self) -> Result<SourceTgConnectionEntry, BuildError> {
        Ok(SourceTgConnectionEntry {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
        })
    }
}
