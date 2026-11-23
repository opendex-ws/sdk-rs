pub use crate::prelude::*;

/// countEq, countGte, and countLte compare the list length with an integer from 0 to 64. Bounds are inclusive.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomMetaCountPredicate {
    pub field: String,
    pub op: CustomMetaCountOperator,
    pub value: i64,
}

impl CustomMetaCountPredicate {
    pub fn builder() -> CustomMetaCountPredicateBuilder {
        <CustomMetaCountPredicateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomMetaCountPredicateBuilder {
    field: Option<String>,
    op: Option<CustomMetaCountOperator>,
    value: Option<i64>,
}

impl CustomMetaCountPredicateBuilder {
    pub fn field(mut self, value: impl Into<String>) -> Self {
        self.field = Some(value.into());
        self
    }

    pub fn op(mut self, value: CustomMetaCountOperator) -> Self {
        self.op = Some(value);
        self
    }

    pub fn value(mut self, value: i64) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomMetaCountPredicate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`field`](CustomMetaCountPredicateBuilder::field)
    /// - [`op`](CustomMetaCountPredicateBuilder::op)
    /// - [`value`](CustomMetaCountPredicateBuilder::value)
    pub fn build(self) -> Result<CustomMetaCountPredicate, BuildError> {
        Ok(CustomMetaCountPredicate {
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
