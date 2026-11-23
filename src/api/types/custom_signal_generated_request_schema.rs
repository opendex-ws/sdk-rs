pub use crate::prelude::*;

/// Published JSON Schema for call requests. The standard fields and active custom fields appear in properties. Custom extension keywords describe normalization, enum matching, and decimal limits that a JSON Schema validator does not enforce by itself.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalGeneratedRequestSchema {
    #[serde(rename = "$schema")]
    pub schema: CustomSignalGeneratedRequestSchemaSchema,
    pub r#type: CustomSignalGeneratedRequestSchemaType,
    #[serde(rename = "additionalProperties")]
    pub additional_properties: bool,
    /// Contains `tokenAddress`, chain, `callerName`, and each required custom field key.
    pub required: Vec<String>,
    pub properties: CustomSignalGeneratedRequestSchemaProperties,
}

impl CustomSignalGeneratedRequestSchema {
    pub fn builder() -> CustomSignalGeneratedRequestSchemaBuilder {
        <CustomSignalGeneratedRequestSchemaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalGeneratedRequestSchemaBuilder {
    schema: Option<CustomSignalGeneratedRequestSchemaSchema>,
    r#type: Option<CustomSignalGeneratedRequestSchemaType>,
    additional_properties: Option<bool>,
    required: Option<Vec<String>>,
    properties: Option<CustomSignalGeneratedRequestSchemaProperties>,
}

impl CustomSignalGeneratedRequestSchemaBuilder {
    pub fn schema(mut self, value: CustomSignalGeneratedRequestSchemaSchema) -> Self {
        self.schema = Some(value);
        self
    }

    pub fn r#type(mut self, value: CustomSignalGeneratedRequestSchemaType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn additional_properties(mut self, value: bool) -> Self {
        self.additional_properties = Some(value);
        self
    }

    pub fn required(mut self, value: Vec<String>) -> Self {
        self.required = Some(value);
        self
    }

    pub fn properties(mut self, value: CustomSignalGeneratedRequestSchemaProperties) -> Self {
        self.properties = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalGeneratedRequestSchema`].
    /// This method will fail if any of the following fields are not set:
    /// - [`schema`](CustomSignalGeneratedRequestSchemaBuilder::schema)
    /// - [`r#type`](CustomSignalGeneratedRequestSchemaBuilder::r#type)
    /// - [`additional_properties`](CustomSignalGeneratedRequestSchemaBuilder::additional_properties)
    /// - [`required`](CustomSignalGeneratedRequestSchemaBuilder::required)
    /// - [`properties`](CustomSignalGeneratedRequestSchemaBuilder::properties)
    pub fn build(self) -> Result<CustomSignalGeneratedRequestSchema, BuildError> {
        Ok(CustomSignalGeneratedRequestSchema {
            schema: self
                .schema
                .ok_or_else(|| BuildError::missing_field("schema"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            additional_properties: self
                .additional_properties
                .ok_or_else(|| BuildError::missing_field("additional_properties"))?,
            required: self
                .required
                .ok_or_else(|| BuildError::missing_field("required"))?,
            properties: self
                .properties
                .ok_or_else(|| BuildError::missing_field("properties"))?,
        })
    }
}
