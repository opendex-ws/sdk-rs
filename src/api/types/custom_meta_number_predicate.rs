pub use crate::prelude::*;

/// eq compares a scalar number; gte and lte are inclusive scalar bounds. itemEq, itemGte, and itemLte match any one numeric list item. value is a number.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CustomMetaNumberPredicate {
    pub field: String,
    pub op: CustomMetaNumberOperator,
    pub value: ExactDecimal,
}

impl CustomMetaNumberPredicate {
    pub fn builder() -> CustomMetaNumberPredicateBuilder {
        <CustomMetaNumberPredicateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomMetaNumberPredicateBuilder {
    field: Option<String>,
    op: Option<CustomMetaNumberOperator>,
    value: Option<ExactDecimal>,
}

impl CustomMetaNumberPredicateBuilder {
    pub fn field(mut self, value: impl Into<String>) -> Self {
        self.field = Some(value.into());
        self
    }

    pub fn op(mut self, value: CustomMetaNumberOperator) -> Self {
        self.op = Some(value);
        self
    }

    pub fn value(mut self, value: ExactDecimal) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomMetaNumberPredicate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`field`](CustomMetaNumberPredicateBuilder::field)
    /// - [`op`](CustomMetaNumberPredicateBuilder::op)
    /// - [`value`](CustomMetaNumberPredicateBuilder::value)
    pub fn build(self) -> Result<CustomMetaNumberPredicate, BuildError> {
        Ok(CustomMetaNumberPredicate {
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
