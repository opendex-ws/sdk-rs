pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalStringListField {
    /// Whether clients can offer this active field for new metadata filters. Historical filter resolution includes fields that were filterable in any published revision.
    pub filterable: bool,
    /// Type of each list item. Lists contain at most 64 unique normalized items and can be empty. Lists cannot contain `null`.
    #[serde(rename = "itemType")]
    pub item_type: CustomSignalStringListItemType,
    /// Stable custom metadata key at the webhook request root and in `callerMeta`. The key permanently identifies its field type within the integration.
    pub key: String,
    /// Whether new webhook calls must contain this custom field. Optional fields must be omitted when absent; `null` is not a custom field value.
    pub required: bool,
    pub r#type: CustomSignalListFieldType,
}

impl CustomSignalStringListField {
    pub fn builder() -> CustomSignalStringListFieldBuilder {
        <CustomSignalStringListFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalStringListFieldBuilder {
    filterable: Option<bool>,
    item_type: Option<CustomSignalStringListItemType>,
    key: Option<String>,
    required: Option<bool>,
    r#type: Option<CustomSignalListFieldType>,
}

impl CustomSignalStringListFieldBuilder {
    pub fn filterable(mut self, value: bool) -> Self {
        self.filterable = Some(value);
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

    pub fn required(mut self, value: bool) -> Self {
        self.required = Some(value);
        self
    }

    pub fn r#type(mut self, value: CustomSignalListFieldType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalStringListField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`filterable`](CustomSignalStringListFieldBuilder::filterable)
    /// - [`item_type`](CustomSignalStringListFieldBuilder::item_type)
    /// - [`key`](CustomSignalStringListFieldBuilder::key)
    /// - [`required`](CustomSignalStringListFieldBuilder::required)
    /// - [`r#type`](CustomSignalStringListFieldBuilder::r#type)
    pub fn build(self) -> Result<CustomSignalStringListField, BuildError> {
        Ok(CustomSignalStringListField {
            filterable: self
                .filterable
                .ok_or_else(|| BuildError::missing_field("filterable"))?,
            item_type: self
                .item_type
                .ok_or_else(|| BuildError::missing_field("item_type"))?,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            required: self
                .required
                .ok_or_else(|| BuildError::missing_field("required"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
