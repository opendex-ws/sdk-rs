pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalGeneratedCallerNameSchema {
    pub r#type: CustomSignalGeneratedCallerNameSchemaType,
    #[serde(rename = "minLength")]
    pub min_length: i64,
    #[serde(rename = "x-opendex-normalization")]
    pub x_opendex_normalization: CustomSignalGeneratedCallerNameSchemaXOpendexNormalization,
    #[serde(rename = "x-opendex-normalized-max-length")]
    pub x_opendex_normalized_max_length: i64,
}

impl CustomSignalGeneratedCallerNameSchema {
    pub fn builder() -> CustomSignalGeneratedCallerNameSchemaBuilder {
        <CustomSignalGeneratedCallerNameSchemaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalGeneratedCallerNameSchemaBuilder {
    r#type: Option<CustomSignalGeneratedCallerNameSchemaType>,
    min_length: Option<i64>,
    x_opendex_normalization: Option<CustomSignalGeneratedCallerNameSchemaXOpendexNormalization>,
    x_opendex_normalized_max_length: Option<i64>,
}

impl CustomSignalGeneratedCallerNameSchemaBuilder {
    pub fn r#type(mut self, value: CustomSignalGeneratedCallerNameSchemaType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn min_length(mut self, value: i64) -> Self {
        self.min_length = Some(value);
        self
    }

    pub fn x_opendex_normalization(
        mut self,
        value: CustomSignalGeneratedCallerNameSchemaXOpendexNormalization,
    ) -> Self {
        self.x_opendex_normalization = Some(value);
        self
    }

    pub fn x_opendex_normalized_max_length(mut self, value: i64) -> Self {
        self.x_opendex_normalized_max_length = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalGeneratedCallerNameSchema`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CustomSignalGeneratedCallerNameSchemaBuilder::r#type)
    /// - [`min_length`](CustomSignalGeneratedCallerNameSchemaBuilder::min_length)
    /// - [`x_opendex_normalization`](CustomSignalGeneratedCallerNameSchemaBuilder::x_opendex_normalization)
    /// - [`x_opendex_normalized_max_length`](CustomSignalGeneratedCallerNameSchemaBuilder::x_opendex_normalized_max_length)
    pub fn build(self) -> Result<CustomSignalGeneratedCallerNameSchema, BuildError> {
        Ok(CustomSignalGeneratedCallerNameSchema {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            min_length: self
                .min_length
                .ok_or_else(|| BuildError::missing_field("min_length"))?,
            x_opendex_normalization: self
                .x_opendex_normalization
                .ok_or_else(|| BuildError::missing_field("x_opendex_normalization"))?,
            x_opendex_normalized_max_length: self
                .x_opendex_normalized_max_length
                .ok_or_else(|| BuildError::missing_field("x_opendex_normalized_max_length"))?,
        })
    }
}
