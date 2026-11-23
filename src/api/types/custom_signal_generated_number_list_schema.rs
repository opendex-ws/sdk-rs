pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CustomSignalGeneratedNumberListSchema {
    pub r#type: CustomSignalGeneratedNumberListSchemaType,
    #[serde(rename = "maxItems")]
    pub max_items: i64,
    #[serde(rename = "uniqueItems")]
    pub unique_items: bool,
    pub items: CustomSignalGeneratedNumberSchema,
}

impl CustomSignalGeneratedNumberListSchema {
    pub fn builder() -> CustomSignalGeneratedNumberListSchemaBuilder {
        <CustomSignalGeneratedNumberListSchemaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalGeneratedNumberListSchemaBuilder {
    r#type: Option<CustomSignalGeneratedNumberListSchemaType>,
    max_items: Option<i64>,
    unique_items: Option<bool>,
    items: Option<CustomSignalGeneratedNumberSchema>,
}

impl CustomSignalGeneratedNumberListSchemaBuilder {
    pub fn r#type(mut self, value: CustomSignalGeneratedNumberListSchemaType) -> Self {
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

    pub fn items(mut self, value: CustomSignalGeneratedNumberSchema) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalGeneratedNumberListSchema`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CustomSignalGeneratedNumberListSchemaBuilder::r#type)
    /// - [`max_items`](CustomSignalGeneratedNumberListSchemaBuilder::max_items)
    /// - [`unique_items`](CustomSignalGeneratedNumberListSchemaBuilder::unique_items)
    /// - [`items`](CustomSignalGeneratedNumberListSchemaBuilder::items)
    pub fn build(self) -> Result<CustomSignalGeneratedNumberListSchema, BuildError> {
        Ok(CustomSignalGeneratedNumberListSchema {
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
