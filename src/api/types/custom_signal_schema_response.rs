pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalSchemaResponse {
    /// Active custom fields at the webhook request root. Number bounds are canonical decimal strings in this configuration.
    pub fields: Vec<CustomSignalFieldDefinition>,
    /// Complete ingestion JSON Schema, including standard request fields, custom fields, required keys, supported chains, and x-opendex normalization and decimal constraints. Numeric minimum and maximum are numeric values.
    #[serde(rename = "jsonSchema")]
    pub json_schema: CustomSignalGeneratedRequestSchema,
    /// Published schema revision used to validate new webhook calls.
    pub revision: i64,
}

impl CustomSignalSchemaResponse {
    pub fn builder() -> CustomSignalSchemaResponseBuilder {
        <CustomSignalSchemaResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalSchemaResponseBuilder {
    fields: Option<Vec<CustomSignalFieldDefinition>>,
    json_schema: Option<CustomSignalGeneratedRequestSchema>,
    revision: Option<i64>,
}

impl CustomSignalSchemaResponseBuilder {
    pub fn fields(mut self, value: Vec<CustomSignalFieldDefinition>) -> Self {
        self.fields = Some(value);
        self
    }

    pub fn json_schema(mut self, value: CustomSignalGeneratedRequestSchema) -> Self {
        self.json_schema = Some(value);
        self
    }

    pub fn revision(mut self, value: i64) -> Self {
        self.revision = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalSchemaResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fields`](CustomSignalSchemaResponseBuilder::fields)
    /// - [`json_schema`](CustomSignalSchemaResponseBuilder::json_schema)
    /// - [`revision`](CustomSignalSchemaResponseBuilder::revision)
    pub fn build(self) -> Result<CustomSignalSchemaResponse, BuildError> {
        Ok(CustomSignalSchemaResponse {
            fields: self
                .fields
                .ok_or_else(|| BuildError::missing_field("fields"))?,
            json_schema: self
                .json_schema
                .ok_or_else(|| BuildError::missing_field("json_schema"))?,
            revision: self
                .revision
                .ok_or_else(|| BuildError::missing_field("revision"))?,
        })
    }
}
