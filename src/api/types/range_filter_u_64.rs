pub use crate::prelude::*;

/// A min/max range filter. Both bounds are inclusive and optional.
/// Omit a bound to leave it unbounded (e.g. `{"min": 1000}` means >= 1000 with no upper limit).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RangeFilterU64 {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
}

impl RangeFilterU64 {
    pub fn builder() -> RangeFilterU64Builder {
        <RangeFilterU64Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RangeFilterU64Builder {
    max: Option<i64>,
    min: Option<i64>,
}

impl RangeFilterU64Builder {
    pub fn max(mut self, value: i64) -> Self {
        self.max = Some(value);
        self
    }

    pub fn min(mut self, value: i64) -> Self {
        self.min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RangeFilterU64`].
    pub fn build(self) -> Result<RangeFilterU64, BuildError> {
        Ok(RangeFilterU64 {
            max: self.max,
            min: self.min,
        })
    }
}
