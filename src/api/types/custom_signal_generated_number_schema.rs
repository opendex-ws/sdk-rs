pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CustomSignalGeneratedNumberSchema {
    pub r#type: CustomSignalGeneratedNumberSchemaType,
    #[serde(rename = "x-opendex-max-integer-digits")]
    pub x_opendex_max_integer_digits: i64,
    #[serde(rename = "x-opendex-max-fractional-digits")]
    pub x_opendex_max_fractional_digits: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum: Option<ExactDecimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum: Option<ExactDecimal>,
    #[serde(rename = "multipleOf")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiple_of: Option<i64>,
}

impl CustomSignalGeneratedNumberSchema {
    pub fn builder() -> CustomSignalGeneratedNumberSchemaBuilder {
        <CustomSignalGeneratedNumberSchemaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomSignalGeneratedNumberSchemaBuilder {
    r#type: Option<CustomSignalGeneratedNumberSchemaType>,
    x_opendex_max_integer_digits: Option<i64>,
    x_opendex_max_fractional_digits: Option<i64>,
    minimum: Option<ExactDecimal>,
    maximum: Option<ExactDecimal>,
    multiple_of: Option<i64>,
}

impl CustomSignalGeneratedNumberSchemaBuilder {
    pub fn r#type(mut self, value: CustomSignalGeneratedNumberSchemaType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn x_opendex_max_integer_digits(mut self, value: i64) -> Self {
        self.x_opendex_max_integer_digits = Some(value);
        self
    }

    pub fn x_opendex_max_fractional_digits(mut self, value: i64) -> Self {
        self.x_opendex_max_fractional_digits = Some(value);
        self
    }

    pub fn minimum(mut self, value: ExactDecimal) -> Self {
        self.minimum = Some(value);
        self
    }

    pub fn maximum(mut self, value: ExactDecimal) -> Self {
        self.maximum = Some(value);
        self
    }

    pub fn multiple_of(mut self, value: i64) -> Self {
        self.multiple_of = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomSignalGeneratedNumberSchema`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](CustomSignalGeneratedNumberSchemaBuilder::r#type)
    /// - [`x_opendex_max_integer_digits`](CustomSignalGeneratedNumberSchemaBuilder::x_opendex_max_integer_digits)
    /// - [`x_opendex_max_fractional_digits`](CustomSignalGeneratedNumberSchemaBuilder::x_opendex_max_fractional_digits)
    pub fn build(self) -> Result<CustomSignalGeneratedNumberSchema, BuildError> {
        Ok(CustomSignalGeneratedNumberSchema {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            x_opendex_max_integer_digits: self
                .x_opendex_max_integer_digits
                .ok_or_else(|| BuildError::missing_field("x_opendex_max_integer_digits"))?,
            x_opendex_max_fractional_digits: self
                .x_opendex_max_fractional_digits
                .ok_or_else(|| BuildError::missing_field("x_opendex_max_fractional_digits"))?,
            minimum: self.minimum,
            maximum: self.maximum,
            multiple_of: self.multiple_of,
        })
    }
}
