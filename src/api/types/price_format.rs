pub use crate::prelude::*;

/// Formatting hints for candle values: token prices or fully diluted market capitalization, both in USD. `precision` specifies the number of decimal places to display, and `minMove` specifies the smallest increment in the candle value's units.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PriceFormat {
    /// Smallest display increment for candle values, in the same units as the corresponding price or market-cap value. Use it with `precision` to configure chart formatting; a REST candle response with no candles returns 0.01.
    #[serde(rename = "minMove")]
    #[serde(with = "crate::core::number_serializers")]
    pub min_move: f64,
    /// Number of decimal places to use when displaying candle price or market-cap values. Price candles use 4, 6, 8, 10, or 12; market-cap candles use 2, 4, or 6. A REST candle response with no candles uses 2.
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
