pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketOverviewChangeSeries5M {
    /// rounded public-unit number token for this relative field.
    #[serde(rename = "changePercent")]
    #[serde(with = "crate::core::number_serializers")]
    pub change_percent: f64,
}

impl MarketOverviewChangeSeries5M {
    pub fn builder() -> MarketOverviewChangeSeries5MBuilder {
        <MarketOverviewChangeSeries5MBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewChangeSeries5MBuilder {
    change_percent: Option<f64>,
}

impl MarketOverviewChangeSeries5MBuilder {
    pub fn change_percent(mut self, value: f64) -> Self {
        self.change_percent = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewChangeSeries5M`].
    /// This method will fail if any of the following fields are not set:
    /// - [`change_percent`](MarketOverviewChangeSeries5MBuilder::change_percent)
    pub fn build(self) -> Result<MarketOverviewChangeSeries5M, BuildError> {
        Ok(MarketOverviewChangeSeries5M {
            change_percent: self
                .change_percent
                .ok_or_else(|| BuildError::missing_field("change_percent"))?,
        })
    }
}
