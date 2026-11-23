pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalEnumField {
    /// Whether clients can offer this active field for new metadata filters. Historical filter resolution includes fields that were filterable in any published revision.
    pub filterable: bool,
    /// Stable custom metadata key at the webhook request root and in `callerMeta`. The key permanently identifies its field type within the integration.
    pub key: String,
    /// Allowed active enum options. Values are trimmed, NFC-normalized, and matched with Unicode case folding; stored values use the configured spelling. Historical filter options come from `knownEnumOptions`.
    pub options: Vec<String>,
    /// Whether new webhook calls must contain this custom field. Optional fields must be omitted when absent; `null` is not a custom field value.
    pub required: bool,
    pub r#type: CustomSignalEnumFieldType,
}

impl CustomSignalEnumField {
    pub fn builder() -> CustomSignalEnumFieldBuilder {
        <CustomSignalEnumFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalEnumFieldBuilder {
    filterable: Option<bool>,
    key: Option<String>,
    options: Option<Vec<String>>,
    required: Option<bool>,
    r#type: Option<CustomSignalEnumFieldType>,
}

impl CustomSignalEnumFieldBuilder {
    pub fn filterable(mut self, value: bool) -> Self {
        self.filterable = Some(value);
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn options(mut self, value: Vec<String>) -> Self {
        self.options = Some(value);
        self
    }

    pub fn required(mut self, value: bool) -> Self {
        self.required = Some(value);
        self
    }

    pub fn r#type(mut self, value: CustomSignalEnumFieldType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalEnumField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`filterable`](CustomSignalEnumFieldBuilder::filterable)
    /// - [`key`](CustomSignalEnumFieldBuilder::key)
    /// - [`options`](CustomSignalEnumFieldBuilder::options)
    /// - [`required`](CustomSignalEnumFieldBuilder::required)
    /// - [`r#type`](CustomSignalEnumFieldBuilder::r#type)
    pub fn build(self) -> Result<CustomSignalEnumField, BuildError> {
        Ok(CustomSignalEnumField {
            filterable: self
                .filterable
                .ok_or_else(|| BuildError::missing_field("filterable"))?,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            options: self
                .options
                .ok_or_else(|| BuildError::missing_field("options"))?,
            required: self
                .required
                .ok_or_else(|| BuildError::missing_field("required"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
