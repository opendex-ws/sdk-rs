pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WatchlistSourceItemOne {
    pub automation: TradeAutomation,
    /// Public identifier of the caller source. Use it to identify or select this `CALLER` source.
    pub id: String,
    /// Human-readable name of the caller source.
    pub name: String,
    /// Photo identifier for the `CALLER` source avatar, or `null` when no caller photo is available. When non-`null`, use it with `GET /v2/avatar/{photoId}` to fetch the image.
    #[serde(rename = "photoId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_id: Option<String>,
    /// Identifies this item as a `CALLER` source.
    pub r#type: WatchlistSourceItemOneType,
}

impl WatchlistSourceItemOne {
    pub fn builder() -> WatchlistSourceItemOneBuilder {
        <WatchlistSourceItemOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistSourceItemOneBuilder {
    automation: Option<TradeAutomation>,
    id: Option<String>,
    name: Option<String>,
    photo_id: Option<String>,
    r#type: Option<WatchlistSourceItemOneType>,
}

impl WatchlistSourceItemOneBuilder {
    pub fn automation(mut self, value: TradeAutomation) -> Self {
        self.automation = Some(value);
        self
    }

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

    pub fn r#type(mut self, value: WatchlistSourceItemOneType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistSourceItemOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`automation`](WatchlistSourceItemOneBuilder::automation)
    /// - [`id`](WatchlistSourceItemOneBuilder::id)
    /// - [`name`](WatchlistSourceItemOneBuilder::name)
    /// - [`r#type`](WatchlistSourceItemOneBuilder::r#type)
    pub fn build(self) -> Result<WatchlistSourceItemOne, BuildError> {
        Ok(WatchlistSourceItemOne {
            automation: self
                .automation
                .ok_or_else(|| BuildError::missing_field("automation"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            photo_id: self.photo_id,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
