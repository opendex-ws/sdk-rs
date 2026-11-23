pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomSignalGeneratedEnumSchema {
    pub r#type: CustomSignalGeneratedEnumSchemaType,
    #[serde(rename = "minLength")]
    pub min_length: i64,
    #[serde(rename = "x-opendex-normalization")]
    pub x_opendex_normalization: CustomSignalGeneratedEnumSchemaXOpendexNormalization,
    #[serde(rename = "x-opendex-normalized-max-length")]
    pub x_opendex_normalized_max_length: i64,
    #[serde(rename = "x-opendex-enum-values")]
    pub x_opendex_enum_values: Vec<String>,
    #[serde(rename = "x-opendex-enum-match")]
    pub x_opendex_enum_match: CustomSignalGeneratedEnumSchemaXOpendexEnumMatch,
}

impl CustomSignalGeneratedEnumSchema {
    pub fn builder() -> CustomSignalGeneratedEnumSchemaBuilder {
        <CustomSignalGeneratedEnumSchemaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalGeneratedEnumSchemaBuilder {
    r#type: Option<CustomSignalGeneratedEnumSchemaType>,
    min_length: Option<i64>,
    x_opendex_normalization: Option<CustomSignalGeneratedEnumSchemaXOpendexNormalization>,
    x_opendex_normalized_max_length: Option<i64>,
    x_opendex_enum_values: Option<Vec<String>>,
    x_opendex_enum_match: Option<CustomSignalGeneratedEnumSchemaXOpendexEnumMatch>,
}

impl CustomSignalGeneratedEnumSchemaBuilder {
    pub fn r#type(mut self, value: CustomSignalGeneratedEnumSchemaType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn min_length(mut self, value: i64) -> Self {
        self.min_length = Some(value);
        self
    }

    pub fn x_opendex_normalization(
        mut self,
        value: CustomSignalGeneratedEnumSchemaXOpendexNormalization,
    ) -> Self {
        self.x_opendex_normalization = Some(value);
        self
    }

    pub fn x_opendex_normalized_max_length(mut self, value: i64) -> Self {
        self.x_opendex_normalized_max_length = Some(value);
        self
    }

    pub fn x_opendex_enum_values(mut self, value: Vec<String>) -> Self {
        self.x_opendex_enum_values = Some(value);
        self
    }

    pub fn x_opendex_enum_match(
        mut self,
        value: CustomSignalGeneratedEnumSchemaXOpendexEnumMatch,
    ) -> Self {
        self.x_opendex_enum_match = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalGeneratedEnumSchema`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CustomSignalGeneratedEnumSchemaBuilder::r#type)
    /// - [`min_length`](CustomSignalGeneratedEnumSchemaBuilder::min_length)
    /// - [`x_opendex_normalization`](CustomSignalGeneratedEnumSchemaBuilder::x_opendex_normalization)
    /// - [`x_opendex_normalized_max_length`](CustomSignalGeneratedEnumSchemaBuilder::x_opendex_normalized_max_length)
    /// - [`x_opendex_enum_values`](CustomSignalGeneratedEnumSchemaBuilder::x_opendex_enum_values)
    /// - [`x_opendex_enum_match`](CustomSignalGeneratedEnumSchemaBuilder::x_opendex_enum_match)
    pub fn build(self) -> Result<CustomSignalGeneratedEnumSchema, BuildError> {
        Ok(CustomSignalGeneratedEnumSchema {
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
            x_opendex_enum_values: self
                .x_opendex_enum_values
                .ok_or_else(|| BuildError::missing_field("x_opendex_enum_values"))?,
            x_opendex_enum_match: self
                .x_opendex_enum_match
                .ok_or_else(|| BuildError::missing_field("x_opendex_enum_match"))?,
        })
    }
}
