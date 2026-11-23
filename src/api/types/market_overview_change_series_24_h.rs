pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketOverviewChangeSeries24H {
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "changePercent")]
    #[serde(with = "crate::core::number_serializers")]
    pub change_percent: f64,
}

impl MarketOverviewChangeSeries24H {
    pub fn builder() -> MarketOverviewChangeSeries24HBuilder {
        <MarketOverviewChangeSeries24HBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewChangeSeries24HBuilder {
    change_percent: Option<f64>,
}

impl MarketOverviewChangeSeries24HBuilder {
    pub fn change_percent(mut self, value: f64) -> Self {
        self.change_percent = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewChangeSeries24H`].
    /// This method will fail if any of the following fields are not set:
    /// - [`change_percent`](MarketOverviewChangeSeries24HBuilder::change_percent)
    pub fn build(self) -> Result<MarketOverviewChangeSeries24H, BuildError> {
        Ok(MarketOverviewChangeSeries24H {
            change_percent: self
                .change_percent
                .ok_or_else(|| BuildError::missing_field("change_percent"))?,
        })
    }
}
