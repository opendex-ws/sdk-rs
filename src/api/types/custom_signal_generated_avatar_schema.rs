pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CustomSignalGeneratedAvatarSchema {
    pub r#type: Vec<String>,
}

impl CustomSignalGeneratedAvatarSchema {
    pub fn builder() -> CustomSignalGeneratedAvatarSchemaBuilder {
        <CustomSignalGeneratedAvatarSchemaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalGeneratedAvatarSchemaBuilder {
    r#type: Option<Vec<String>>,
}

impl CustomSignalGeneratedAvatarSchemaBuilder {
    pub fn r#type(mut self, value: Vec<String>) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalGeneratedAvatarSchema`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CustomSignalGeneratedAvatarSchemaBuilder::r#type)
    pub fn build(self) -> Result<CustomSignalGeneratedAvatarSchema, BuildError> {
        Ok(CustomSignalGeneratedAvatarSchema {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
