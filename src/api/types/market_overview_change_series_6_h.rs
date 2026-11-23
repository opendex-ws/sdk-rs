pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketOverviewChangeSeries6H {
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "changePercent")]
    #[serde(with = "crate::core::number_serializers")]
    pub change_percent: f64,
}

impl MarketOverviewChangeSeries6H {
    pub fn builder() -> MarketOverviewChangeSeries6HBuilder {
        <MarketOverviewChangeSeries6HBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewChangeSeries6HBuilder {
    change_percent: Option<f64>,
}

impl MarketOverviewChangeSeries6HBuilder {
    pub fn change_percent(mut self, value: f64) -> Self {
        self.change_percent = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewChangeSeries6H`].
    /// This method will fail if any of the following fields are not set:
    /// - [`change_percent`](MarketOverviewChangeSeries6HBuilder::change_percent)
    pub fn build(self) -> Result<MarketOverviewChangeSeries6H, BuildError> {
        Ok(MarketOverviewChangeSeries6H {
            change_percent: self
                .change_percent
                .ok_or_else(|| BuildError::missing_field("change_percent"))?,
        })
    }
}
