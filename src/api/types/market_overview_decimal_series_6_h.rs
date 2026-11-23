pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketOverviewDecimalSeries6H {
    /// rounded plain number token for this decimal field.
    #[serde(with = "crate::core::number_serializers")]
    pub value: f64,
    /// Exact unrounded plain decimal string for this decimal field.
    #[serde(rename = "valueStr")]
    pub value_str: String,
}

impl MarketOverviewDecimalSeries6H {
    pub fn builder() -> MarketOverviewDecimalSeries6HBuilder {
        <MarketOverviewDecimalSeries6HBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewDecimalSeries6HBuilder {
    value: Option<f64>,
    value_str: Option<String>,
}

impl MarketOverviewDecimalSeries6HBuilder {
    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    pub fn value_str(mut self, value: impl Into<String>) -> Self {
        self.value_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewDecimalSeries6H`].
    /// This method will fail if any of the following fields are not set:
    /// - [`value`](MarketOverviewDecimalSeries6HBuilder::value)
    /// - [`value_str`](MarketOverviewDecimalSeries6HBuilder::value_str)
    pub fn build(self) -> Result<MarketOverviewDecimalSeries6H, BuildError> {
        Ok(MarketOverviewDecimalSeries6H {
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
            value_str: self
                .value_str
                .ok_or_else(|| BuildError::missing_field("value_str"))?,
        })
    }
}
