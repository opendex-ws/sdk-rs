pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalGeneratedAddressSchema {
    pub r#type: CustomSignalGeneratedAddressSchemaType,
}

impl CustomSignalGeneratedAddressSchema {
    pub fn builder() -> CustomSignalGeneratedAddressSchemaBuilder {
        <CustomSignalGeneratedAddressSchemaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalGeneratedAddressSchemaBuilder {
    r#type: Option<CustomSignalGeneratedAddressSchemaType>,
}

impl CustomSignalGeneratedAddressSchemaBuilder {
    pub fn r#type(mut self, value: CustomSignalGeneratedAddressSchemaType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalGeneratedAddressSchema`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CustomSignalGeneratedAddressSchemaBuilder::r#type)
    pub fn build(self) -> Result<CustomSignalGeneratedAddressSchema, BuildError> {
        Ok(CustomSignalGeneratedAddressSchema {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
