pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalGeneratedEnumListSchema {
    pub r#type: CustomSignalGeneratedEnumListSchemaType,
    #[serde(rename = "maxItems")]
    pub max_items: i64,
    #[serde(rename = "uniqueItems")]
    pub unique_items: bool,
    pub items: CustomSignalGeneratedEnumSchema,
}

impl CustomSignalGeneratedEnumListSchema {
    pub fn builder() -> CustomSignalGeneratedEnumListSchemaBuilder {
        <CustomSignalGeneratedEnumListSchemaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalGeneratedEnumListSchemaBuilder {
    r#type: Option<CustomSignalGeneratedEnumListSchemaType>,
    max_items: Option<i64>,
    unique_items: Option<bool>,
    items: Option<CustomSignalGeneratedEnumSchema>,
}

impl CustomSignalGeneratedEnumListSchemaBuilder {
    pub fn r#type(mut self, value: CustomSignalGeneratedEnumListSchemaType) -> Self {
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

    pub fn items(mut self, value: CustomSignalGeneratedEnumSchema) -> Self {
        self.items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalGeneratedEnumListSchema`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CustomSignalGeneratedEnumListSchemaBuilder::r#type)
    /// - [`max_items`](CustomSignalGeneratedEnumListSchemaBuilder::max_items)
    /// - [`unique_items`](CustomSignalGeneratedEnumListSchemaBuilder::unique_items)
    /// - [`items`](CustomSignalGeneratedEnumListSchemaBuilder::items)
    pub fn build(self) -> Result<CustomSignalGeneratedEnumListSchema, BuildError> {
        Ok(CustomSignalGeneratedEnumListSchema {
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
