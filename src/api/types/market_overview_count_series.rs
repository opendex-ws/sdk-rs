pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MarketOverviewCountSeries {
    #[serde(rename = "1h")]
    pub _1_h: i64,
    #[serde(rename = "24h")]
    pub _24_h: i64,
    #[serde(rename = "5m")]
    pub _5_m: i64,
    #[serde(rename = "6h")]
    pub _6_h: i64,
}

impl MarketOverviewCountSeries {
    pub fn builder() -> MarketOverviewCountSeriesBuilder {
        <MarketOverviewCountSeriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewCountSeriesBuilder {
    _1_h: Option<i64>,
    _24_h: Option<i64>,
    _5_m: Option<i64>,
    _6_h: Option<i64>,
}

impl MarketOverviewCountSeriesBuilder {
    pub fn _1_h(mut self, value: i64) -> Self {
        self._1_h = Some(value);
        self
    }

    pub fn _24_h(mut self, value: i64) -> Self {
        self._24_h = Some(value);
        self
    }

    pub fn _5_m(mut self, value: i64) -> Self {
        self._5_m = Some(value);
        self
    }

    pub fn _6_h(mut self, value: i64) -> Self {
        self._6_h = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewCountSeries`].
    /// This method will fail if any of the following fields are not set:
    /// - [`_1_h`](MarketOverviewCountSeriesBuilder::_1_h)
    /// - [`_24_h`](MarketOverviewCountSeriesBuilder::_24_h)
    /// - [`_5_m`](MarketOverviewCountSeriesBuilder::_5_m)
    /// - [`_6_h`](MarketOverviewCountSeriesBuilder::_6_h)
    pub fn build(self) -> Result<MarketOverviewCountSeries, BuildError> {
        Ok(MarketOverviewCountSeries {
            _1_h: self._1_h.ok_or_else(|| BuildError::missing_field("_1_h"))?,
            _24_h: self._24_h.ok_or_else(|| BuildError::missing_field("_24_h"))?,
            _5_m: self._5_m.ok_or_else(|| BuildError::missing_field("_5_m"))?,
            _6_h: self._6_h.ok_or_else(|| BuildError::missing_field("_6_h"))?,
        })
    }
}
