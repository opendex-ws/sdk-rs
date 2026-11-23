pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalGeneratedStringListSchema {
    pub r#type: CustomSignalGeneratedStringListSchemaType,
    #[serde(rename = "maxItems")]
    pub max_items: i64,
    #[serde(rename = "uniqueItems")]
    pub unique_items: bool,
    pub items: CustomSignalGeneratedStringSchema,
}

impl CustomSignalGeneratedStringListSchema {
    pub fn builder() -> CustomSignalGeneratedStringListSchemaBuilder {
        <CustomSignalGeneratedStringListSchemaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalGeneratedStringListSchemaBuilder {
    r#type: Option<CustomSignalGeneratedStringListSchemaType>,
    max_items: Option<i64>,
    unique_items: Option<bool>,
    items: Option<CustomSignalGeneratedStringSchema>,
}

impl CustomSignalGeneratedStringListSchemaBuilder {
    pub fn r#type(mut self, value: CustomSignalGeneratedStringListSchemaType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn max_items(mut self, value: i64) -> Self {
        self.max_items = Some(value);
        self
    }

    pub fn unique_items(mut self, value: bool) -> Self {
        self.unique_items = Some(value);
        self
    }

    pub fn items(mut self, value: CustomSignalGeneratedStringSchema) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalGeneratedStringListSchema`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CustomSignalGeneratedStringListSchemaBuilder::r#type)
    /// - [`max_items`](CustomSignalGeneratedStringListSchemaBuilder::max_items)
    /// - [`unique_items`](CustomSignalGeneratedStringListSchemaBuilder::unique_items)
    /// - [`items`](CustomSignalGeneratedStringListSchemaBuilder::items)
    pub fn build(self) -> Result<CustomSignalGeneratedStringListSchema, BuildError> {
        Ok(CustomSignalGeneratedStringListSchema {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            max_items: self
                .max_items
                .ok_or_else(|| BuildError::missing_field("max_items"))?,
            unique_items: self
                .unique_items
                .ok_or_else(|| BuildError::missing_field("unique_items"))?,
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
        })
    }
}
