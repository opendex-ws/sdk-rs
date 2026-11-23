pub use crate::prelude::*;

/// Options for the trading-page sections. All five sections are requested regardless of whether their properties are omitted, set to `null`, or empty.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradingPageSources {
    /// Options for the active-trades section, which always loads. A non-`null` `cursor` is currently rejected.
    #[serde(rename = "activeTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_trades: Option<CursorPageSource>,
    /// Options for the completed-trades section, which always loads. A non-`null` `cursor` is currently rejected.
    #[serde(rename = "completedTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_trades: Option<CursorPageSource>,
    /// Empty marker. The settings section loads whether or not you send it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<FixedPageSource>,
    /// Empty marker. The trade-presets section loads whether or not you send it.
    #[serde(rename = "tradePresets")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_presets: Option<FixedPageSource>,
    /// Empty marker. The wallets section loads whether or not you send it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<FixedPageSource>,
}

impl TradingPageSources {
    pub fn builder() -> TradingPageSourcesBuilder {
        <TradingPageSourcesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradingPageSourcesBuilder {
    active_trades: Option<CursorPageSource>,
    completed_trades: Option<CursorPageSource>,
    settings: Option<FixedPageSource>,
    trade_presets: Option<FixedPageSource>,
    wallets: Option<FixedPageSource>,
}

impl TradingPageSourcesBuilder {
    pub fn active_trades(mut self, value: CursorPageSource) -> Self {
        self.active_trades = Some(value);
        self
    }

    pub fn completed_trades(mut self, value: CursorPageSource) -> Self {
        self.completed_trades = Some(value);
        self
    }

    pub fn settings(mut self, value: FixedPageSource) -> Self {
        self.settings = Some(value);
        self
    }

    pub fn trade_presets(mut self, value: FixedPageSource) -> Self {
        self.trade_presets = Some(value);
        self
    }

    pub fn wallets(mut self, value: FixedPageSource) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradingPageSources`].
    pub fn build(self) -> Result<TradingPageSources, BuildError> {
        Ok(TradingPageSources {
            active_trades: self.active_trades,
            completed_trades: self.completed_trades,
            settings: self.settings,
            trade_presets: self.trade_presets,
            wallets: self.wallets,
        })
    }
}
