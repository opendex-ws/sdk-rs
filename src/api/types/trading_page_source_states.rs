pub use crate::prelude::*;

/// Describes the authenticated, user-specific sources resolved for a trading-page subscription: active trades, completed trades, settings, trade presets, and wallets. Each source is represented by a PageSourceDescriptor when available and by `null` when unavailable.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradingPageSourceStates {
    /// Descriptor for the authenticated, user-specific windowed source of active trades (`trades:active`), including the resolved subscription window and cursors when available. The value is `null` when the source is unavailable.
    #[serde(rename = "activeTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_trades: Option<PageSourceDescriptor>,
    /// Descriptor for the authenticated, user-specific windowed source of completed trades (`trades:completed`), including the resolved subscription window and cursors when available. The value is `null` when the source is unavailable.
    #[serde(rename = "completedTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_trades: Option<PageSourceDescriptor>,
    /// Descriptor for the authenticated, user-specific topic source of trading-page settings (`user:settings`). The value is `null` when the source is unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<PageSourceDescriptor>,
    /// Descriptor for the authenticated, user-specific topic source of trade presets (`trade:presets`). The value is `null` when the source is unavailable.
    #[serde(rename = "tradePresets")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_presets: Option<PageSourceDescriptor>,
    /// Descriptor for the authenticated, user-specific topic source of wallets (`user:wallets`). The value is `null` when the source is unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<PageSourceDescriptor>,
}

impl TradingPageSourceStates {
    pub fn builder() -> TradingPageSourceStatesBuilder {
        <TradingPageSourceStatesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradingPageSourceStatesBuilder {
    active_trades: Option<PageSourceDescriptor>,
    completed_trades: Option<PageSourceDescriptor>,
    settings: Option<PageSourceDescriptor>,
    trade_presets: Option<PageSourceDescriptor>,
    wallets: Option<PageSourceDescriptor>,
}

impl TradingPageSourceStatesBuilder {
    pub fn active_trades(mut self, value: PageSourceDescriptor) -> Self {
        self.active_trades = Some(value);
        self
    }

    pub fn completed_trades(mut self, value: PageSourceDescriptor) -> Self {
        self.completed_trades = Some(value);
        self
    }

    pub fn settings(mut self, value: PageSourceDescriptor) -> Self {
        self.settings = Some(value);
        self
    }

    pub fn trade_presets(mut self, value: PageSourceDescriptor) -> Self {
        self.trade_presets = Some(value);
        self
    }

    pub fn wallets(mut self, value: PageSourceDescriptor) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradingPageSourceStates`].
    pub fn build(self) -> Result<TradingPageSourceStates, BuildError> {
        Ok(TradingPageSourceStates {
            active_trades: self.active_trades,
            completed_trades: self.completed_trades,
            settings: self.settings,
            trade_presets: self.trade_presets,
            wallets: self.wallets,
        })
    }
}
