pub use crate::prelude::*;

/// eq applies to boolean fields. exists applies to historically optional fields of any type and compares presence with the boolean value.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomMetaBooleanPredicate {
    pub field: String,
    pub op: CustomMetaBooleanOperator,
    pub value: bool,
}

impl CustomMetaBooleanPredicate {
    pub fn builder() -> CustomMetaBooleanPredicateBuilder {
        <CustomMetaBooleanPredicateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomMetaBooleanPredicateBuilder {
    field: Option<String>,
    op: Option<CustomMetaBooleanOperator>,
    value: Option<bool>,
}

impl CustomMetaBooleanPredicateBuilder {
    pub fn field(mut self, value: impl Into<String>) -> Self {
        self.field = Some(value.into());
        self
    }

    pub fn op(mut self, value: CustomMetaBooleanOperator) -> Self {
        self.op = Some(value);
        self
    }

    pub fn value(mut self, value: bool) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomMetaBooleanPredicate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`field`](CustomMetaBooleanPredicateBuilder::field)
    /// - [`op`](CustomMetaBooleanPredicateBuilder::op)
    /// - [`value`](CustomMetaBooleanPredicateBuilder::value)
    pub fn build(self) -> Result<CustomMetaBooleanPredicate, BuildError> {
        Ok(CustomMetaBooleanPredicate {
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
