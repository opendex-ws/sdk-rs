pub use crate::prelude::*;

/// Composite authenticated trading-page response containing active and completed trades, trade presets, user settings, wallets, and metadata for unavailable sources.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradingPageResponse {
    /// The user's active trades, or `null` when the source fails.
    #[serde(rename = "activeTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_trades: Option<ActiveTradesResponse>,
    /// The user's completed trades, or `null` when the source fails.
    #[serde(rename = "completedTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_trades: Option<CompletedTradesResponse>,
    /// Sections that failed to load, each with a reason and whether retrying may help.
    pub meta: PageMeta,
    /// The user's settings, or `null` when the source fails. Users with nothing saved get the defaults.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<SettingsResponse>,
    /// The user's `S1`, `S2`, and `S3` trade presets, or `null` when the source fails. A `null` slot is unconfigured.
    #[serde(rename = "tradePresets")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_presets: Option<TradePresetsResponse>,
    /// The user's wallets and their assets, or `null` when the source fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<UserWalletsResponse>,
}

impl TradingPageResponse {
    pub fn builder() -> TradingPageResponseBuilder {
        <TradingPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradingPageResponseBuilder {
    active_trades: Option<ActiveTradesResponse>,
    completed_trades: Option<CompletedTradesResponse>,
    meta: Option<PageMeta>,
    settings: Option<SettingsResponse>,
    trade_presets: Option<TradePresetsResponse>,
    wallets: Option<UserWalletsResponse>,
}

impl TradingPageResponseBuilder {
    pub fn active_trades(mut self, value: ActiveTradesResponse) -> Self {
        self.active_trades = Some(value);
        self
    }

    pub fn completed_trades(mut self, value: CompletedTradesResponse) -> Self {
        self.completed_trades = Some(value);
        self
    }

    pub fn meta(mut self, value: PageMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn settings(mut self, value: SettingsResponse) -> Self {
        self.settings = Some(value);
        self
    }

    pub fn trade_presets(mut self, value: TradePresetsResponse) -> Self {
        self.trade_presets = Some(value);
        self
    }

    pub fn wallets(mut self, value: UserWalletsResponse) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradingPageResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`meta`](TradingPageResponseBuilder::meta)
    pub fn build(self) -> Result<TradingPageResponse, BuildError> {
        Ok(TradingPageResponse {
            active_trades: self.active_trades,
            completed_trades: self.completed_trades,
            meta: self.meta.ok_or_else(|| BuildError::missing_field("meta"))?,
            settings: self.settings,
            trade_presets: self.trade_presets,
            wallets: self.wallets,
        })
    }
}
