pub use crate::prelude::*;

/// Percentage change from the preceding equal-length window. Zero when the previous value is zero.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MarketOverviewChangeSeries {
    #[serde(rename = "1h")]
    pub _1_h: MarketOverviewChangeSeries1H,
    #[serde(rename = "24h")]
    pub _24_h: MarketOverviewChangeSeries24H,
    #[serde(rename = "5m")]
    pub _5_m: MarketOverviewChangeSeries5M,
    #[serde(rename = "6h")]
    pub _6_h: MarketOverviewChangeSeries6H,
}

impl MarketOverviewChangeSeries {
    pub fn builder() -> MarketOverviewChangeSeriesBuilder {
        <MarketOverviewChangeSeriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MarketOverviewChangeSeriesBuilder {
    _1_h: Option<MarketOverviewChangeSeries1H>,
    _24_h: Option<MarketOverviewChangeSeries24H>,
    _5_m: Option<MarketOverviewChangeSeries5M>,
    _6_h: Option<MarketOverviewChangeSeries6H>,
}

impl MarketOverviewChangeSeriesBuilder {
    pub fn _1_h(mut self, value: MarketOverviewChangeSeries1H) -> Self {
        self._1_h = Some(value);
        self
    }

    pub fn _24_h(mut self, value: MarketOverviewChangeSeries24H) -> Self {
        self._24_h = Some(value);
        self
    }

    pub fn _5_m(mut self, value: MarketOverviewChangeSeries5M) -> Self {
        self._5_m = Some(value);
        self
    }

    pub fn _6_h(mut self, value: MarketOverviewChangeSeries6H) -> Self {
        self._6_h = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MarketOverviewChangeSeries`].
    /// This method will fail if any of the following fields are not set:
    /// - [`_1_h`](MarketOverviewChangeSeriesBuilder::_1_h)
    /// - [`_24_h`](MarketOverviewChangeSeriesBuilder::_24_h)
    /// - [`_5_m`](MarketOverviewChangeSeriesBuilder::_5_m)
    /// - [`_6_h`](MarketOverviewChangeSeriesBuilder::_6_h)
    pub fn build(self) -> Result<MarketOverviewChangeSeries, BuildError> {
        Ok(MarketOverviewChangeSeries {
            _1_h: self._1_h.ok_or_else(|| BuildError::missing_field("_1_h"))?,
            _24_h: self._24_h.ok_or_else(|| BuildError::missing_field("_24_h"))?,
            _5_m: self._5_m.ok_or_else(|| BuildError::missing_field("_5_m"))?,
            _6_h: self._6_h.ok_or_else(|| BuildError::missing_field("_6_h"))?,
        })
    }
}
