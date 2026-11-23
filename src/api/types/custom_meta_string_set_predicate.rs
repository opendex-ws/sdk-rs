pub use crate::prelude::*;

/// in matches one enum value; containsAny matches at least one list item; containsAll requires every supplied item. Operands are a non-empty array, unique after normalization.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomMetaStringSetPredicate {
    pub field: String,
    pub op: CustomMetaStringSetOperator,
    /// Non-empty set of text operands. Items must also be unique after trimming, NFC normalization, and Unicode case folding. Enum operands must occur in the field's published history.
    pub value: Vec<String>,
}

impl CustomMetaStringSetPredicate {
    pub fn builder() -> CustomMetaStringSetPredicateBuilder {
        <CustomMetaStringSetPredicateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomMetaStringSetPredicateBuilder {
    field: Option<String>,
    op: Option<CustomMetaStringSetOperator>,
    value: Option<Vec<String>>,
}

impl CustomMetaStringSetPredicateBuilder {
    pub fn field(mut self, value: impl Into<String>) -> Self {
        self.field = Some(value.into());
        self
    }

    pub fn op(mut self, value: CustomMetaStringSetOperator) -> Self {
        self.op = Some(value);
        self
    }

    pub fn value(mut self, value: Vec<String>) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CustomMetaStringSetPredicate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`field`](CustomMetaStringSetPredicateBuilder::field)
    /// - [`op`](CustomMetaStringSetPredicateBuilder::op)
    /// - [`value`](CustomMetaStringSetPredicateBuilder::value)
    pub fn build(self) -> Result<CustomMetaStringSetPredicate, BuildError> {
        Ok(CustomMetaStringSetPredicate {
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
