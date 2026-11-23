pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CustomMetaNumberRange {
    pub max: ExactDecimal,
    pub min: ExactDecimal,
}

impl CustomMetaNumberRange {
    pub fn builder() -> CustomMetaNumberRangeBuilder {
        <CustomMetaNumberRangeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomMetaNumberRangeBuilder {
    max: Option<ExactDecimal>,
    min: Option<ExactDecimal>,
}

impl CustomMetaNumberRangeBuilder {
    pub fn max(mut self, value: ExactDecimal) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: ExactDecimal) -> Self {
        self.min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomMetaNumberRange`].
    /// This method will fail if any of the following fields are not set:
    /// - [`max`](CustomMetaNumberRangeBuilder::max)
    /// - [`min`](CustomMetaNumberRangeBuilder::min)
    pub fn build(self) -> Result<CustomMetaNumberRange, BuildError> {
        Ok(CustomMetaNumberRange {
            max: self.max.ok_or_else(|| BuildError::missing_field("max"))?,
            min: self.min.ok_or_else(|| BuildError::missing_field("min"))?,
        })
    }
}
