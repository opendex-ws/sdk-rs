pub use crate::prelude::*;

/// Enriched built-in caller source entry for the autobot source picker. The entry includes a caller identifier and display name; `photoId` may be `null` when no caller image is available.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SourceCallerEntry {
    /// Unique identifier of the caller source entry.
    pub id: String,
    /// Display name of the caller source entry.
    pub name: String,
    /// Identifier of the caller's photo, if there is one.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
}

impl SourceCallerEntry {
    pub fn builder() -> SourceCallerEntryBuilder {
        <SourceCallerEntryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SourceCallerEntryBuilder {
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
}

impl SourceCallerEntryBuilder {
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

    /// Consumes the builder and constructs a [`SourceCallerEntry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](SourceCallerEntryBuilder::id)
    /// - [`name`](SourceCallerEntryBuilder::name)
    pub fn build(self) -> Result<SourceCallerEntry, BuildError> {
        Ok(SourceCallerEntry {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
        })
    }
}
