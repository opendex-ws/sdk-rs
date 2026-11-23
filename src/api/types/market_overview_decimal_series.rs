pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketOverviewDecimalSeries {
    pub _1h: MarketOverviewDecimalSeries1H,
    pub _24h: MarketOverviewDecimalSeries24H,
    pub _5m: MarketOverviewDecimalSeries5M,
    pub _6h: MarketOverviewDecimalSeries6H,
}

impl MarketOverviewDecimalSeries {
    pub fn builder() -> MarketOverviewDecimalSeriesBuilder {
        <MarketOverviewDecimalSeriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewDecimalSeriesBuilder {
    _1h: Option<MarketOverviewDecimalSeries1H>,
    _24h: Option<MarketOverviewDecimalSeries24H>,
    _5m: Option<MarketOverviewDecimalSeries5M>,
    _6h: Option<MarketOverviewDecimalSeries6H>,
}

impl MarketOverviewDecimalSeriesBuilder {
    pub fn _1h(mut self, value: MarketOverviewDecimalSeries1H) -> Self {
        self._1h = Some(value);
        self
    }

    pub fn _24h(mut self, value: MarketOverviewDecimalSeries24H) -> Self {
        self._24h = Some(value);
        self
    }

    pub fn _5m(mut self, value: MarketOverviewDecimalSeries5M) -> Self {
        self._5m = Some(value);
        self
    }

    pub fn _6h(mut self, value: MarketOverviewDecimalSeries6H) -> Self {
        self._6h = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewDecimalSeries`].
    /// This method will fail if any of the following fields are not set:
    /// - [`_1h`](MarketOverviewDecimalSeriesBuilder::_1h)
    /// - [`_24h`](MarketOverviewDecimalSeriesBuilder::_24h)
    /// - [`_5m`](MarketOverviewDecimalSeriesBuilder::_5m)
    /// - [`_6h`](MarketOverviewDecimalSeriesBuilder::_6h)
    pub fn build(self) -> Result<MarketOverviewDecimalSeries, BuildError> {
        Ok(MarketOverviewDecimalSeries {
            _1h: self._1h.ok_or_else(|| BuildError::missing_field("_1h"))?,
            _24h: self._24h.ok_or_else(|| BuildError::missing_field("_24h"))?,
            _5m: self._5m.ok_or_else(|| BuildError::missing_field("_5m"))?,
            _6h: self._6h.ok_or_else(|| BuildError::missing_field("_6h"))?,
        })
    }
}
