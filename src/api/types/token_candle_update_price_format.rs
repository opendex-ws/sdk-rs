pub use crate::prelude::*;

/// Suggested display precision for the candle values, where `precision` is the decimal places and `minMove` the smallest step.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenCandleUpdatePriceFormat {
    /// Smallest display increment for the candle's price or market-capitalization values, expressed in the same units. REST responses with no candles use `0.01`.
    #[serde(rename = "minMove")]
    #[serde(with = "crate::core::number_serializers")]
    pub min_move: f64,
    /// Suggested number of decimal places, taken from the latest close. `price` mode uses 4 to 12, `marketCap` mode 2 to 6.
    pub precision: i64,
}

impl TokenCandleUpdatePriceFormat {
    pub fn builder() -> TokenCandleUpdatePriceFormatBuilder {
        <TokenCandleUpdatePriceFormatBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenCandleUpdatePriceFormatBuilder {
    min_move: Option<f64>,
    precision: Option<i64>,
}

impl TokenCandleUpdatePriceFormatBuilder {
    pub fn min_move(mut self, value: f64) -> Self {
        self.min_move = Some(value);
        self
    }

    pub fn precision(mut self, value: i64) -> Self {
        self.precision = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TokenCandleUpdatePriceFormat`].
    /// This method will fail if any of the following fields are not set:
    /// - [`min_move`](TokenCandleUpdatePriceFormatBuilder::min_move)
    /// - [`precision`](TokenCandleUpdatePriceFormatBuilder::precision)
    pub fn build(self) -> Result<TokenCandleUpdatePriceFormat, BuildError> {
        Ok(TokenCandleUpdatePriceFormat {
            min_move: self
                .min_move
                .ok_or_else(|| BuildError::missing_field("min_move"))?,
            precision: self
                .precision
                .ok_or_else(|| BuildError::missing_field("precision"))?,
        })
    }
}
