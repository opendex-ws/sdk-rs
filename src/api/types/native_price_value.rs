pub use crate::prelude::*;

/// A native-asset price in US dollars, provided as a rounded number and an exact decimal string.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct NativePriceValue {
    /// Native-asset price in US dollars as a number.
    #[serde(rename = "priceUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub price_usd: f64,
    /// Exact decimal string for `priceUsd`.
    #[serde(rename = "priceUsdStr")]
    pub price_usd_str: String,
    /// Counter that increases each time the price feed publishes. Use it to tell
    /// a newer price from an older one. Omitted outside the live feed.
    #[serde(rename = "sourceGeneration")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_generation: Option<i64>,
    /// When the price feed produced this price, as Unix epoch milliseconds.
    /// Omitted outside the live feed.
    #[serde(rename = "sourceTimestampMs")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_timestamp_ms: Option<i64>,
}

impl NativePriceValue {
    pub fn builder() -> NativePriceValueBuilder {
        <NativePriceValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct NativePriceValueBuilder {
    price_usd: Option<f64>,
    price_usd_str: Option<String>,
    source_generation: Option<i64>,
    source_timestamp_ms: Option<i64>,
}

impl NativePriceValueBuilder {
    pub fn price_usd(mut self, value: f64) -> Self {
        self.price_usd = Some(value);
        self
    }

    pub fn price_usd_str(mut self, value: impl Into<String>) -> Self {
        self.price_usd_str = Some(value.into());
        self
    }

    pub fn source_generation(mut self, value: i64) -> Self {
        self.source_generation = Some(value);
        self
    }

    pub fn source_timestamp_ms(mut self, value: i64) -> Self {
        self.source_timestamp_ms = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`NativePriceValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`price_usd`](NativePriceValueBuilder::price_usd)
    /// - [`price_usd_str`](NativePriceValueBuilder::price_usd_str)
    pub fn build(self) -> Result<NativePriceValue, BuildError> {
        Ok(NativePriceValue {
            price_usd: self
                .price_usd
                .ok_or_else(|| BuildError::missing_field("price_usd"))?,
            price_usd_str: self
                .price_usd_str
                .ok_or_else(|| BuildError::missing_field("price_usd_str"))?,
            source_generation: self.source_generation,
            source_timestamp_ms: self.source_timestamp_ms,
        })
    }
}
