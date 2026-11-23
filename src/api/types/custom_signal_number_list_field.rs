pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalNumberListField {
    /// Whether clients can offer this active field for new metadata filters. Historical filter resolution includes fields that were filterable in any published revision.
    pub filterable: bool,
    /// Requires whole-number metadata values for each list item. The generated JSON Schema keeps type number and adds `multipleOf` 1.
    #[serde(rename = "integerOnly")]
    pub integer_only: bool,
    /// Type of each list item. Lists contain at most 64 unique normalized items and can be empty. Lists cannot contain `null`.
    #[serde(rename = "itemType")]
    pub item_type: CustomSignalNumberListItemType,
    /// Stable custom metadata key at the webhook request root and in `callerMeta`. The key permanently identifies its field type within the integration.
    pub key: String,
    /// Optional inclusive maximum as a canonical decimal string in schema configuration. For lists, applies to each item. Omit when unbounded. Actual metadata values and filter operands are numeric values, and generated JSON Schema uses numeric minimum and maximum.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<String>,
    /// Optional inclusive minimum as a canonical decimal string in schema configuration. For lists, applies to each item. Omit when unbounded. Actual metadata values and filter operands are numeric values, and generated JSON Schema uses numeric minimum and maximum.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<String>,
    /// Whether new webhook calls must contain this custom field. Optional fields must be omitted when absent; `null` is not a custom field value.
    pub required: bool,
    pub r#type: CustomSignalListFieldType,
}

impl CustomSignalNumberListField {
    pub fn builder() -> CustomSignalNumberListFieldBuilder {
        <CustomSignalNumberListFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalNumberListFieldBuilder {
    filterable: Option<bool>,
    integer_only: Option<bool>,
    item_type: Option<CustomSignalNumberListItemType>,
    key: Option<String>,
    max: Option<String>,
    min: Option<String>,
    required: Option<bool>,
    r#type: Option<CustomSignalListFieldType>,
}

impl CustomSignalNumberListFieldBuilder {
    pub fn filterable(mut self, value: bool) -> Self {
        self.filterable = Some(value);
        self
    }

    pub fn integer_only(mut self, value: bool) -> Self {
        self.integer_only = Some(value);
        self
    }

    pub fn item_type(mut self, value: CustomSignalNumberListItemType) -> Self {
        self.item_type = Some(value);
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn max(mut self, value: impl Into<String>) -> Self {
        self.max = Some(value.into());
        self
    }

    pub fn min(mut self, value: impl Into<String>) -> Self {
        self.min = Some(value.into());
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

    /// Consumes the builder and constructs a [`CustomSignalNumberListField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`filterable`](CustomSignalNumberListFieldBuilder::filterable)
    /// - [`integer_only`](CustomSignalNumberListFieldBuilder::integer_only)
    /// - [`item_type`](CustomSignalNumberListFieldBuilder::item_type)
    /// - [`key`](CustomSignalNumberListFieldBuilder::key)
    /// - [`required`](CustomSignalNumberListFieldBuilder::required)
    /// - [`r#type`](CustomSignalNumberListFieldBuilder::r#type)
    pub fn build(self) -> Result<CustomSignalNumberListField, BuildError> {
        Ok(CustomSignalNumberListField {
            filterable: self
                .filterable
                .ok_or_else(|| BuildError::missing_field("filterable"))?,
            integer_only: self
                .integer_only
                .ok_or_else(|| BuildError::missing_field("integer_only"))?,
            item_type: self
                .item_type
                .ok_or_else(|| BuildError::missing_field("item_type"))?,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            max: self.max,
            min: self.min,
            required: self
                .required
                .ok_or_else(|| BuildError::missing_field("required"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
