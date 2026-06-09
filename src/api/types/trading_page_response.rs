pub use crate::prelude::*;

/// Full trading page payload.
///
/// Contains active and completed positions, all saved trade config presets, the user's
/// default trade config (if one is set), user settings, and connected wallets. All
/// sub-queries run concurrently.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradingPageResponse {
    #[serde(rename = "activeTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_trades: Option<PaginatedTradeResponse>,
    #[serde(rename = "completedTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_trades: Option<PaginatedTradeResponse>,
    #[serde(rename = "defaultTradeConfig")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_trade_config: Option<V2TradeConfigResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<SettingsResponse>,
    #[serde(rename = "tradeConfigs")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_configs: Option<TradeConfigsResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<WalletsResponse>,
}

impl TradingPageResponse {
    pub fn builder() -> TradingPageResponseBuilder {
        <TradingPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradingPageResponseBuilder {
    active_trades: Option<PaginatedTradeResponse>,
    completed_trades: Option<PaginatedTradeResponse>,
    default_trade_config: Option<V2TradeConfigResponse>,
    settings: Option<SettingsResponse>,
    trade_configs: Option<TradeConfigsResponse>,
    wallets: Option<WalletsResponse>,
}

impl TradingPageResponseBuilder {
    pub fn active_trades(mut self, value: PaginatedTradeResponse) -> Self {
        self.active_trades = Some(value);
        self
    }

    pub fn completed_trades(mut self, value: PaginatedTradeResponse) -> Self {
        self.completed_trades = Some(value);
        self
    }

    pub fn default_trade_config(mut self, value: V2TradeConfigResponse) -> Self {
        self.default_trade_config = Some(value);
        self
    }

    pub fn settings(mut self, value: SettingsResponse) -> Self {
        self.settings = Some(value);
        self
    }

    pub fn trade_configs(mut self, value: TradeConfigsResponse) -> Self {
        self.trade_configs = Some(value);
        self
    }

    pub fn wallets(mut self, value: WalletsResponse) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradingPageResponse`].
    pub fn build(self) -> Result<TradingPageResponse, BuildError> {
        Ok(TradingPageResponse {
            active_trades: self.active_trades,
            completed_trades: self.completed_trades,
            default_trade_config: self.default_trade_config,
            settings: self.settings,
            trade_configs: self.trade_configs,
            wallets: self.wallets,
        })
    }
}
