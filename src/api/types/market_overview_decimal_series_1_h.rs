pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketOverviewDecimalSeries1H {
    /// rounded plain number token for this decimal field.
    #[serde(with = "crate::core::number_serializers")]
    pub value: f64,
    /// Exact unrounded plain decimal string for this decimal field.
    #[serde(rename = "valueStr")]
    pub value_str: String,
}

impl MarketOverviewDecimalSeries1H {
    pub fn builder() -> MarketOverviewDecimalSeries1HBuilder {
        <MarketOverviewDecimalSeries1HBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewDecimalSeries1HBuilder {
    value: Option<f64>,
    value_str: Option<String>,
}

impl MarketOverviewDecimalSeries1HBuilder {
    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    pub fn value_str(mut self, value: impl Into<String>) -> Self {
        self.value_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewDecimalSeries1H`].
    /// This method will fail if any of the following fields are not set:
    /// - [`value`](MarketOverviewDecimalSeries1HBuilder::value)
    /// - [`value_str`](MarketOverviewDecimalSeries1HBuilder::value_str)
    pub fn build(self) -> Result<MarketOverviewDecimalSeries1H, BuildError> {
        Ok(MarketOverviewDecimalSeries1H {
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
            value_str: self
                .value_str
                .ok_or_else(|| BuildError::missing_field("value_str"))?,
        })
    }
}
