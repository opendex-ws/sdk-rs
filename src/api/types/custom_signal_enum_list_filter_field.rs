pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalEnumListFilterField {
    /// True if this field was optional in a published revision or was later removed. Only such fields support exists predicates. Absence before the field was first added does not set this flag. Does not state whether the active field is required.
    #[serde(rename = "everOptional")]
    pub ever_optional: bool,
    #[serde(rename = "itemType")]
    pub item_type: CustomSignalEnumListItemType,
    pub key: String,
    /// Union of enum options across published schema revisions, including retired options. Used to validate historical enum filters; does not list observed call values or only active options.
    #[serde(rename = "knownEnumOptions")]
    pub known_enum_options: Vec<String>,
    pub r#type: CustomSignalListFieldType,
}

impl CustomSignalEnumListFilterField {
    pub fn builder() -> CustomSignalEnumListFilterFieldBuilder {
        <CustomSignalEnumListFilterFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalEnumListFilterFieldBuilder {
    ever_optional: Option<bool>,
    item_type: Option<CustomSignalEnumListItemType>,
    key: Option<String>,
    known_enum_options: Option<Vec<String>>,
    r#type: Option<CustomSignalListFieldType>,
}

impl CustomSignalEnumListFilterFieldBuilder {
    pub fn ever_optional(mut self, value: bool) -> Self {
        self.ever_optional = Some(value);
        self
    }

    pub fn item_type(mut self, value: CustomSignalEnumListItemType) -> Self {
        self.item_type = Some(value);
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn known_enum_options(mut self, value: Vec<String>) -> Self {
        self.known_enum_options = Some(value);
        self
    }

    pub fn r#type(mut self, value: CustomSignalListFieldType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalEnumListFilterField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ever_optional`](CustomSignalEnumListFilterFieldBuilder::ever_optional)
    /// - [`item_type`](CustomSignalEnumListFilterFieldBuilder::item_type)
    /// - [`key`](CustomSignalEnumListFilterFieldBuilder::key)
    /// - [`known_enum_options`](CustomSignalEnumListFilterFieldBuilder::known_enum_options)
    /// - [`r#type`](CustomSignalEnumListFilterFieldBuilder::r#type)
    pub fn build(self) -> Result<CustomSignalEnumListFilterField, BuildError> {
        Ok(CustomSignalEnumListFilterField {
            ever_optional: self
                .ever_optional
                .ok_or_else(|| BuildError::missing_field("ever_optional"))?,
            item_type: self
                .item_type
                .ok_or_else(|| BuildError::missing_field("item_type"))?,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            known_enum_options: self
                .known_enum_options
                .ok_or_else(|| BuildError::missing_field("known_enum_options"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
