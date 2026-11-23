pub use crate::prelude::*;

/// eq compares text and contains matches a literal substring; itemContains matches a substring in any string-list item.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CustomMetaStringPredicate {
    pub field: String,
    pub op: CustomMetaStringOperator,
    pub value: String,
}

impl CustomMetaStringPredicate {
    pub fn builder() -> CustomMetaStringPredicateBuilder {
        <CustomMetaStringPredicateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CustomMetaStringPredicateBuilder {
    field: Option<String>,
    op: Option<CustomMetaStringOperator>,
    value: Option<String>,
}

impl CustomMetaStringPredicateBuilder {
    pub fn field(mut self, value: impl Into<String>) -> Self {
        self.field = Some(value.into());
        self
    }

    pub fn op(mut self, value: CustomMetaStringOperator) -> Self {
        self.op = Some(value);
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CustomMetaStringPredicate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`field`](CustomMetaStringPredicateBuilder::field)
    /// - [`op`](CustomMetaStringPredicateBuilder::op)
    /// - [`value`](CustomMetaStringPredicateBuilder::value)
    pub fn build(self) -> Result<CustomMetaStringPredicate, BuildError> {
        Ok(CustomMetaStringPredicate {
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
