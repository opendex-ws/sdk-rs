pub use crate::prelude::*;

/// Percentage change from the preceding equal-length window. Zero when the previous value is zero.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketOverviewChangeSeries {
    pub _1h: MarketOverviewChangeSeries1H,
    pub _24h: MarketOverviewChangeSeries24H,
    pub _5m: MarketOverviewChangeSeries5M,
    pub _6h: MarketOverviewChangeSeries6H,
}

impl MarketOverviewChangeSeries {
    pub fn builder() -> MarketOverviewChangeSeriesBuilder {
        <MarketOverviewChangeSeriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewChangeSeriesBuilder {
    _1h: Option<MarketOverviewChangeSeries1H>,
    _24h: Option<MarketOverviewChangeSeries24H>,
    _5m: Option<MarketOverviewChangeSeries5M>,
    _6h: Option<MarketOverviewChangeSeries6H>,
}

impl MarketOverviewChangeSeriesBuilder {
    pub fn _1h(mut self, value: MarketOverviewChangeSeries1H) -> Self {
        self._1h = Some(value);
        self
    }

    pub fn _24h(mut self, value: MarketOverviewChangeSeries24H) -> Self {
        self._24h = Some(value);
        self
    }

    pub fn _5m(mut self, value: MarketOverviewChangeSeries5M) -> Self {
        self._5m = Some(value);
        self
    }

    pub fn _6h(mut self, value: MarketOverviewChangeSeries6H) -> Self {
        self._6h = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewChangeSeries`].
    /// This method will fail if any of the following fields are not set:
    /// - [`_1h`](MarketOverviewChangeSeriesBuilder::_1h)
    /// - [`_24h`](MarketOverviewChangeSeriesBuilder::_24h)
    /// - [`_5m`](MarketOverviewChangeSeriesBuilder::_5m)
    /// - [`_6h`](MarketOverviewChangeSeriesBuilder::_6h)
    pub fn build(self) -> Result<MarketOverviewChangeSeries, BuildError> {
        Ok(MarketOverviewChangeSeries {
            _1h: self._1h.ok_or_else(|| BuildError::missing_field("_1h"))?,
            _24h: self._24h.ok_or_else(|| BuildError::missing_field("_24h"))?,
            _5m: self._5m.ok_or_else(|| BuildError::missing_field("_5m"))?,
            _6h: self._6h.ok_or_else(|| BuildError::missing_field("_6h"))?,
        })
    }
}
