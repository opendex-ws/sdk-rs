pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalBooleanField {
    /// Whether clients can offer this active field for new metadata filters. Historical filter resolution includes fields that were filterable in any published revision.
    pub filterable: bool,
    /// Stable custom metadata key at the webhook request root and in `callerMeta`. The key permanently identifies its field type within the integration.
    pub key: String,
    /// Whether new webhook calls must contain this custom field. Optional fields must be omitted when absent; `null` is not a custom field value.
    pub required: bool,
    pub r#type: CustomSignalBooleanFieldType,
}

impl CustomSignalBooleanField {
    pub fn builder() -> CustomSignalBooleanFieldBuilder {
        <CustomSignalBooleanFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalBooleanFieldBuilder {
    filterable: Option<bool>,
    key: Option<String>,
    required: Option<bool>,
    r#type: Option<CustomSignalBooleanFieldType>,
}

impl CustomSignalBooleanFieldBuilder {
    pub fn filterable(mut self, value: bool) -> Self {
        self.filterable = Some(value);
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

    pub fn r#type(mut self, value: CustomSignalBooleanFieldType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalBooleanField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`filterable`](CustomSignalBooleanFieldBuilder::filterable)
    /// - [`key`](CustomSignalBooleanFieldBuilder::key)
    /// - [`required`](CustomSignalBooleanFieldBuilder::required)
    /// - [`r#type`](CustomSignalBooleanFieldBuilder::r#type)
    pub fn build(self) -> Result<CustomSignalBooleanField, BuildError> {
        Ok(CustomSignalBooleanField {
            filterable: self
                .filterable
                .ok_or_else(|| BuildError::missing_field("filterable"))?,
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
