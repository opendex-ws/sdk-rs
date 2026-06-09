pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PriceFormat {
    #[serde(rename = "minMove")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub min_move: f64,
    #[serde(default)]
    pub precision: i64,
}

impl PriceFormat {
    pub fn builder() -> PriceFormatBuilder {
        <PriceFormatBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PriceFormatBuilder {
    min_move: Option<f64>,
    precision: Option<i64>,
}

impl PriceFormatBuilder {
    pub fn min_move(mut self, value: f64) -> Self {
        self.min_move = Some(value);
        self
    }

    pub fn precision(mut self, value: i64) -> Self {
        self.precision = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PriceFormat`].
    /// This method will fail if any of the following fields are not set:
    /// - [`min_move`](PriceFormatBuilder::min_move)
    /// - [`precision`](PriceFormatBuilder::precision)
    pub fn build(self) -> Result<PriceFormat, BuildError> {
        Ok(PriceFormat {
            min_move: self
                .min_move
                .ok_or_else(|| BuildError::missing_field("min_move"))?,
            precision: self
                .precision
                .ok_or_else(|| BuildError::missing_field("precision"))?,
        })
    }
}
