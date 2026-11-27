pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketOverviewDecimalSeries {
    #[serde(rename = "1h")]
    pub _1_h: MarketOverviewDecimalSeries1H,
    #[serde(rename = "24h")]
    pub _24_h: MarketOverviewDecimalSeries24H,
    #[serde(rename = "5m")]
    pub _5_m: MarketOverviewDecimalSeries5M,
    #[serde(rename = "6h")]
    pub _6_h: MarketOverviewDecimalSeries6H,
}

impl MarketOverviewDecimalSeries {
    pub fn builder() -> MarketOverviewDecimalSeriesBuilder {
        <MarketOverviewDecimalSeriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewDecimalSeriesBuilder {
    _1_h: Option<MarketOverviewDecimalSeries1H>,
    _24_h: Option<MarketOverviewDecimalSeries24H>,
    _5_m: Option<MarketOverviewDecimalSeries5M>,
    _6_h: Option<MarketOverviewDecimalSeries6H>,
}

impl MarketOverviewDecimalSeriesBuilder {
    pub fn _1_h(mut self, value: MarketOverviewDecimalSeries1H) -> Self {
        self._1_h = Some(value);
        self
    }

    pub fn _24_h(mut self, value: MarketOverviewDecimalSeries24H) -> Self {
        self._24_h = Some(value);
        self
    }

    pub fn _5_m(mut self, value: MarketOverviewDecimalSeries5M) -> Self {
        self._5_m = Some(value);
        self
    }

    pub fn _6_h(mut self, value: MarketOverviewDecimalSeries6H) -> Self {
        self._6_h = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewDecimalSeries`].
    /// This method will fail if any of the following fields are not set:
    /// - [`_1_h`](MarketOverviewDecimalSeriesBuilder::_1_h)
    /// - [`_24_h`](MarketOverviewDecimalSeriesBuilder::_24_h)
    /// - [`_5_m`](MarketOverviewDecimalSeriesBuilder::_5_m)
    /// - [`_6_h`](MarketOverviewDecimalSeriesBuilder::_6_h)
    pub fn build(self) -> Result<MarketOverviewDecimalSeries, BuildError> {
        Ok(MarketOverviewDecimalSeries {
            _1_h: self._1_h.ok_or_else(|| BuildError::missing_field("_1_h"))?,
            _24_h: self._24_h.ok_or_else(|| BuildError::missing_field("_24_h"))?,
            _5_m: self._5_m.ok_or_else(|| BuildError::missing_field("_5_m"))?,
            _6_h: self._6_h.ok_or_else(|| BuildError::missing_field("_6_h"))?,
        })
    }
}
