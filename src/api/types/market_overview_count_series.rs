pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MarketOverviewCountSeries {
    pub _1h: i64,
    pub _24h: i64,
    pub _5m: i64,
    pub _6h: i64,
}

impl MarketOverviewCountSeries {
    pub fn builder() -> MarketOverviewCountSeriesBuilder {
        <MarketOverviewCountSeriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewCountSeriesBuilder {
    _1h: Option<i64>,
    _24h: Option<i64>,
    _5m: Option<i64>,
    _6h: Option<i64>,
}

impl MarketOverviewCountSeriesBuilder {
    pub fn _1h(mut self, value: i64) -> Self {
        self._1h = Some(value);
        self
    }

    pub fn _24h(mut self, value: i64) -> Self {
        self._24h = Some(value);
        self
    }

    pub fn _5m(mut self, value: i64) -> Self {
        self._5m = Some(value);
        self
    }

    pub fn _6h(mut self, value: i64) -> Self {
        self._6h = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewCountSeries`].
    /// This method will fail if any of the following fields are not set:
    /// - [`_1h`](MarketOverviewCountSeriesBuilder::_1h)
    /// - [`_24h`](MarketOverviewCountSeriesBuilder::_24h)
    /// - [`_5m`](MarketOverviewCountSeriesBuilder::_5m)
    /// - [`_6h`](MarketOverviewCountSeriesBuilder::_6h)
    pub fn build(self) -> Result<MarketOverviewCountSeries, BuildError> {
        Ok(MarketOverviewCountSeries {
            _1h: self._1h.ok_or_else(|| BuildError::missing_field("_1h"))?,
            _24h: self._24h.ok_or_else(|| BuildError::missing_field("_24h"))?,
            _5m: self._5m.ok_or_else(|| BuildError::missing_field("_5m"))?,
            _6h: self._6h.ok_or_else(|| BuildError::missing_field("_6h"))?,
        })
    }
}
