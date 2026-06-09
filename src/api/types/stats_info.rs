pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct StatsInfo {
    #[serde(default)]
    pub _1h: TimeframeStats,
    #[serde(default)]
    pub _24h: TimeframeStats,
    #[serde(default)]
    pub _5m: TimeframeStats,
    #[serde(default)]
    pub _6h: TimeframeStats,
}

impl StatsInfo {
    pub fn builder() -> StatsInfoBuilder {
        <StatsInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StatsInfoBuilder {
    _1h: Option<TimeframeStats>,
    _24h: Option<TimeframeStats>,
    _5m: Option<TimeframeStats>,
    _6h: Option<TimeframeStats>,
}

impl StatsInfoBuilder {
    pub fn _1h(mut self, value: TimeframeStats) -> Self {
        self._1h = Some(value);
        self
    }

    pub fn _24h(mut self, value: TimeframeStats) -> Self {
        self._24h = Some(value);
        self
    }

    pub fn _5m(mut self, value: TimeframeStats) -> Self {
        self._5m = Some(value);
        self
    }

    pub fn _6h(mut self, value: TimeframeStats) -> Self {
        self._6h = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StatsInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`_1h`](StatsInfoBuilder::_1h)
    /// - [`_24h`](StatsInfoBuilder::_24h)
    /// - [`_5m`](StatsInfoBuilder::_5m)
    /// - [`_6h`](StatsInfoBuilder::_6h)
    pub fn build(self) -> Result<StatsInfo, BuildError> {
        Ok(StatsInfo {
            _1h: self._1h.ok_or_else(|| BuildError::missing_field("_1h"))?,
            _24h: self._24h.ok_or_else(|| BuildError::missing_field("_24h"))?,
            _5m: self._5m.ok_or_else(|| BuildError::missing_field("_5m"))?,
            _6h: self._6h.ok_or_else(|| BuildError::missing_field("_6h"))?,
        })
    }
}
