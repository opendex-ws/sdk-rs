pub use crate::prelude::*;

/// itemBetween matches any one number-list item in the inclusive interval value.min to value.max. Both bounds are numeric values and min must not exceed max.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CustomMetaNumberRangePredicate {
    pub field: String,
    pub op: CustomMetaNumberRangeOperator,
    pub value: CustomMetaNumberRange,
}

impl CustomMetaNumberRangePredicate {
    pub fn builder() -> CustomMetaNumberRangePredicateBuilder {
        <CustomMetaNumberRangePredicateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomMetaNumberRangePredicateBuilder {
    field: Option<String>,
    op: Option<CustomMetaNumberRangeOperator>,
    value: Option<CustomMetaNumberRange>,
}

impl CustomMetaNumberRangePredicateBuilder {
    pub fn field(mut self, value: impl Into<String>) -> Self {
        self.field = Some(value.into());
        self
    }

    pub fn op(mut self, value: CustomMetaNumberRangeOperator) -> Self {
        self.op = Some(value);
        self
    }

    pub fn value(mut self, value: CustomMetaNumberRange) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomMetaNumberRangePredicate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`field`](CustomMetaNumberRangePredicateBuilder::field)
    /// - [`op`](CustomMetaNumberRangePredicateBuilder::op)
    /// - [`value`](CustomMetaNumberRangePredicateBuilder::value)
    pub fn build(self) -> Result<CustomMetaNumberRangePredicate, BuildError> {
        Ok(CustomMetaNumberRangePredicate {
            field: self
                .field
                .ok_or_else(|| BuildError::missing_field("field"))?,
            op: self.op.ok_or_else(|| BuildError::missing_field("op"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
