pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalGeneratedChainSchema {
    pub r#type: CustomSignalGeneratedChainSchemaType,
    /// Chain names configured when this schema revision was published.
    pub r#enum: Vec<Chain>,
}

impl CustomSignalGeneratedChainSchema {
    pub fn builder() -> CustomSignalGeneratedChainSchemaBuilder {
        <CustomSignalGeneratedChainSchemaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalGeneratedChainSchemaBuilder {
    r#type: Option<CustomSignalGeneratedChainSchemaType>,
    r#enum: Option<Vec<Chain>>,
}

impl CustomSignalGeneratedChainSchemaBuilder {
    pub fn r#type(mut self, value: CustomSignalGeneratedChainSchemaType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn r#enum(mut self, value: Vec<Chain>) -> Self {
        self.r#enum = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalGeneratedChainSchema`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CustomSignalGeneratedChainSchemaBuilder::r#type)
    /// - [`r#enum`](CustomSignalGeneratedChainSchemaBuilder::r#enum)
    pub fn build(self) -> Result<CustomSignalGeneratedChainSchema, BuildError> {
        Ok(CustomSignalGeneratedChainSchema {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            r#enum: self
                .r#enum
                .ok_or_else(|| BuildError::missing_field("r#enum"))?,
        })
    }
}
