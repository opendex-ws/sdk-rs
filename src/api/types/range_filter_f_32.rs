pub use crate::prelude::*;

/// A min/max range filter. Both bounds are inclusive and optional.
/// Omit a bound to leave it unbounded (e.g. `{"min": 1000}` means >= 1000 with no upper limit).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RangeFilterF32 {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub max: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub min: Option<f64>,
}

impl RangeFilterF32 {
    pub fn builder() -> RangeFilterF32Builder {
        <RangeFilterF32Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RangeFilterF32Builder {
    max: Option<f64>,
    min: Option<f64>,
}

impl RangeFilterF32Builder {
    pub fn max(mut self, value: f64) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: f64) -> Self {
        self.min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RangeFilterF32`].
    pub fn build(self) -> Result<RangeFilterF32, BuildError> {
        Ok(RangeFilterF32 {
            max: self.max,
            min: self.min,
        })
    }
}
