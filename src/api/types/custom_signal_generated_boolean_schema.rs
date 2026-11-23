pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalGeneratedBooleanSchema {
    pub r#type: CustomSignalGeneratedBooleanSchemaType,
}

impl CustomSignalGeneratedBooleanSchema {
    pub fn builder() -> CustomSignalGeneratedBooleanSchemaBuilder {
        <CustomSignalGeneratedBooleanSchemaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalGeneratedBooleanSchemaBuilder {
    r#type: Option<CustomSignalGeneratedBooleanSchemaType>,
}

impl CustomSignalGeneratedBooleanSchemaBuilder {
    pub fn r#type(mut self, value: CustomSignalGeneratedBooleanSchemaType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalGeneratedBooleanSchema`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CustomSignalGeneratedBooleanSchemaBuilder::r#type)
    pub fn build(self) -> Result<CustomSignalGeneratedBooleanSchema, BuildError> {
        Ok(CustomSignalGeneratedBooleanSchema {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
