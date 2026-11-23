pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistListTriggerSourceId {
    /// Identifier of the caller that produced the event.
    pub id: String,
    /// Display name of the caller that produced the event.
    pub name: String,
    /// Identifier for the caller's avatar image, or `null` when no avatar is available. When present, use it with GET /v2/avatar/{photoId}.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    /// Identifies this as a caller source; always `CALLER` in this variant.
    pub r#type: WatchlistListTriggerSourceIdType,
}

impl WatchlistListTriggerSourceId {
    pub fn builder() -> WatchlistListTriggerSourceIdBuilder {
        <WatchlistListTriggerSourceIdBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistListTriggerSourceIdBuilder {
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
    r#type: Option<WatchlistListTriggerSourceIdType>,
}

impl WatchlistListTriggerSourceIdBuilder {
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

    pub fn r#type(mut self, value: WatchlistListTriggerSourceIdType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistListTriggerSourceId`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](WatchlistListTriggerSourceIdBuilder::id)
    /// - [`name`](WatchlistListTriggerSourceIdBuilder::name)
    /// - [`r#type`](WatchlistListTriggerSourceIdBuilder::r#type)
    pub fn build(self) -> Result<WatchlistListTriggerSourceId, BuildError> {
        Ok(WatchlistListTriggerSourceId {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
