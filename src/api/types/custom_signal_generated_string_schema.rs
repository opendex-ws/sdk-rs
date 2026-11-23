pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalGeneratedStringSchema {
    pub r#type: CustomSignalGeneratedStringSchemaType,
    #[serde(rename = "minLength")]
    pub min_length: i64,
    #[serde(rename = "x-opendex-normalization")]
    pub x_opendex_normalization: CustomSignalGeneratedStringSchemaXOpendexNormalization,
    #[serde(rename = "x-opendex-normalized-max-length")]
    pub x_opendex_normalized_max_length: i64,
}

impl CustomSignalGeneratedStringSchema {
    pub fn builder() -> CustomSignalGeneratedStringSchemaBuilder {
        <CustomSignalGeneratedStringSchemaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalGeneratedStringSchemaBuilder {
    r#type: Option<CustomSignalGeneratedStringSchemaType>,
    min_length: Option<i64>,
    x_opendex_normalization: Option<CustomSignalGeneratedStringSchemaXOpendexNormalization>,
    x_opendex_normalized_max_length: Option<i64>,
}

impl CustomSignalGeneratedStringSchemaBuilder {
    pub fn r#type(mut self, value: CustomSignalGeneratedStringSchemaType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn min_length(mut self, value: i64) -> Self {
        self.min_length = Some(value);
        self
    }

    pub fn x_opendex_normalization(
        mut self,
        value: CustomSignalGeneratedStringSchemaXOpendexNormalization,
    ) -> Self {
        self.x_opendex_normalization = Some(value);
        self
    }

    pub fn x_opendex_normalized_max_length(mut self, value: i64) -> Self {
        self.x_opendex_normalized_max_length = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalGeneratedStringSchema`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CustomSignalGeneratedStringSchemaBuilder::r#type)
    /// - [`min_length`](CustomSignalGeneratedStringSchemaBuilder::min_length)
    /// - [`x_opendex_normalization`](CustomSignalGeneratedStringSchemaBuilder::x_opendex_normalization)
    /// - [`x_opendex_normalized_max_length`](CustomSignalGeneratedStringSchemaBuilder::x_opendex_normalized_max_length)
    pub fn build(self) -> Result<CustomSignalGeneratedStringSchema, BuildError> {
        Ok(CustomSignalGeneratedStringSchema {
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
