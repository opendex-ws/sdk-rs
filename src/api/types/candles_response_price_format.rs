pub use crate::prelude::*;

/// Suggested display precision for the OHLC values, where `precision` is the number of decimal places and `minMove` the smallest step. In `marketCap` mode the values stay USD prices when no conversion is available.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CandlesResponsePriceFormat {
    /// Smallest display step, matching `precision`. Use it for formatting only, not for validation.
    #[serde(rename = "minMove")]
    #[serde(with = "crate::core::number_serializers")]
    pub min_move: f64,
    /// Suggested number of decimal places, taken from the latest close. `price` mode uses 4 to 12, `marketCap` mode 2 to 6.
    pub precision: i64,
}

impl CandlesResponsePriceFormat {
    pub fn builder() -> CandlesResponsePriceFormatBuilder {
        <CandlesResponsePriceFormatBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CandlesResponsePriceFormatBuilder {
    min_move: Option<f64>,
    precision: Option<i64>,
}

impl CandlesResponsePriceFormatBuilder {
    pub fn min_move(mut self, value: f64) -> Self {
        self.min_move = Some(value);
        self
    }

    pub fn precision(mut self, value: i64) -> Self {
        self.precision = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CandlesResponsePriceFormat`].
    /// This method will fail if any of the following fields are not set:
    /// - [`min_move`](CandlesResponsePriceFormatBuilder::min_move)
    /// - [`precision`](CandlesResponsePriceFormatBuilder::precision)
    pub fn build(self) -> Result<CandlesResponsePriceFormat, BuildError> {
        Ok(CandlesResponsePriceFormat {
            min_move: self
                .min_move
                .ok_or_else(|| BuildError::missing_field("min_move"))?,
            precision: self
                .precision
                .ok_or_else(|| BuildError::missing_field("precision"))?,
        })
    }
}
