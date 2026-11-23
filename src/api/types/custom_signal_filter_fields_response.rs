pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CustomSignalFilterFieldsResponse {
    pub fields: Vec<CustomSignalFilterField>,
}

impl CustomSignalFilterFieldsResponse {
    pub fn builder() -> CustomSignalFilterFieldsResponseBuilder {
        <CustomSignalFilterFieldsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalFilterFieldsResponseBuilder {
    fields: Option<Vec<CustomSignalFilterField>>,
}

impl CustomSignalFilterFieldsResponseBuilder {
    pub fn fields(mut self, value: Vec<CustomSignalFilterField>) -> Self {
        self.fields = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalFilterFieldsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fields`](CustomSignalFilterFieldsResponseBuilder::fields)
    pub fn build(self) -> Result<CustomSignalFilterFieldsResponse, BuildError> {
        Ok(CustomSignalFilterFieldsResponse {
            fields: self
                .fields
                .ok_or_else(|| BuildError::missing_field("fields"))?,
        })
    }
}
