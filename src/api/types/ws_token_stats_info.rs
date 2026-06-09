pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WsTokenStatsInfo {
    #[serde(default)]
    pub _1h: WsTokenStatsTimeframe,
    #[serde(default)]
    pub _24h: WsTokenStatsTimeframe,
    #[serde(default)]
    pub _5m: WsTokenStatsTimeframe,
    #[serde(default)]
    pub _6h: WsTokenStatsTimeframe,
}

impl WsTokenStatsInfo {
    pub fn builder() -> WsTokenStatsInfoBuilder {
        <WsTokenStatsInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsTokenStatsInfoBuilder {
    _1h: Option<WsTokenStatsTimeframe>,
    _24h: Option<WsTokenStatsTimeframe>,
    _5m: Option<WsTokenStatsTimeframe>,
    _6h: Option<WsTokenStatsTimeframe>,
}

impl WsTokenStatsInfoBuilder {
    pub fn _1h(mut self, value: WsTokenStatsTimeframe) -> Self {
        self._1h = Some(value);
        self
    }

    pub fn _24h(mut self, value: WsTokenStatsTimeframe) -> Self {
        self._24h = Some(value);
        self
    }

    pub fn _5m(mut self, value: WsTokenStatsTimeframe) -> Self {
        self._5m = Some(value);
        self
    }

    pub fn _6h(mut self, value: WsTokenStatsTimeframe) -> Self {
        self._6h = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsTokenStatsInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`_1h`](WsTokenStatsInfoBuilder::_1h)
    /// - [`_24h`](WsTokenStatsInfoBuilder::_24h)
    /// - [`_5m`](WsTokenStatsInfoBuilder::_5m)
    /// - [`_6h`](WsTokenStatsInfoBuilder::_6h)
    pub fn build(self) -> Result<WsTokenStatsInfo, BuildError> {
        Ok(WsTokenStatsInfo {
            _1h: self._1h.ok_or_else(|| BuildError::missing_field("_1h"))?,
            _24h: self._24h.ok_or_else(|| BuildError::missing_field("_24h"))?,
            _5m: self._5m.ok_or_else(|| BuildError::missing_field("_5m"))?,
            _6h: self._6h.ok_or_else(|| BuildError::missing_field("_6h"))?,
        })
    }
}
