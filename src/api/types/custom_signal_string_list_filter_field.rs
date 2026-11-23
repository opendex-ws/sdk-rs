pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalStringListFilterField {
    /// True if this field was optional in a published revision or was later removed. Only such fields support exists predicates. Absence before the field was first added does not set this flag. Does not state whether the active field is required.
    #[serde(rename = "everOptional")]
    pub ever_optional: bool,
    #[serde(rename = "itemType")]
    pub item_type: CustomSignalStringListItemType,
    pub key: String,
    pub r#type: CustomSignalListFieldType,
}

impl CustomSignalStringListFilterField {
    pub fn builder() -> CustomSignalStringListFilterFieldBuilder {
        <CustomSignalStringListFilterFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalStringListFilterFieldBuilder {
    ever_optional: Option<bool>,
    item_type: Option<CustomSignalStringListItemType>,
    key: Option<String>,
    r#type: Option<CustomSignalListFieldType>,
}

impl CustomSignalStringListFilterFieldBuilder {
    pub fn ever_optional(mut self, value: bool) -> Self {
        self.ever_optional = Some(value);
        self
    }

    pub fn item_type(mut self, value: CustomSignalStringListItemType) -> Self {
        self.item_type = Some(value);
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: CustomSignalListFieldType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalStringListFilterField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ever_optional`](CustomSignalStringListFilterFieldBuilder::ever_optional)
    /// - [`item_type`](CustomSignalStringListFilterFieldBuilder::item_type)
    /// - [`key`](CustomSignalStringListFilterFieldBuilder::key)
    /// - [`r#type`](CustomSignalStringListFilterFieldBuilder::r#type)
    pub fn build(self) -> Result<CustomSignalStringListFilterField, BuildError> {
        Ok(CustomSignalStringListFilterField {
            ever_optional: self
                .ever_optional
                .ok_or_else(|| BuildError::missing_field("ever_optional"))?,
            item_type: self
                .item_type
                .ok_or_else(|| BuildError::missing_field("item_type"))?,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
