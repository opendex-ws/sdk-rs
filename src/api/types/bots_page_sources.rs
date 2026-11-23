pub use crate::prelude::*;

/// Optional selectors for the authenticated bots page: bots, statistics, source catalogs, wallets, active and completed trades, logs, and balance changes.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotsPageSources {
    /// Filters, limit, and cursor for active bot trades. It still loads when omitted. `limit` defaults to 20, maximum 100.
    #[serde(rename = "activeTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_trades: Option<GlobalBotTradesPageSource>,
    /// Filters, limit, and cursor for bot balance changes. It still loads when omitted. `limit` defaults to 20, capped at 100.
    #[serde(rename = "balanceChanges")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_changes: Option<BotsBalanceChangesPageSource>,
    /// Filters, limit, and cursor for the bot list. It still loads when omitted. `limit` defaults to 20, capped at 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bots: Option<BotsListPageSource>,
    /// Filters, limit, and cursor for completed bot trades. It still loads when omitted. `limit` defaults to 20, maximum 100.
    #[serde(rename = "completedTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_trades: Option<GlobalBotTradesPageSource>,
    /// Filters, limit, and cursor for bot logs. It still loads when omitted. `limit` defaults to 20, maximum 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logs: Option<BotsLogsPageSource>,
    /// Cursor and search for the five source catalogs. Each returns up to 15 items per page and still loads when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<WatchlistSourcePageSources>,
    /// Filters for the bot statistics section. The section still loads when you omit it, and is not paginated.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stats: Option<BotsStatsPageSource>,
    /// Empty marker. The wallets section loads whether or not you send it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<FixedPageSource>,
}

impl BotsPageSources {
    pub fn builder() -> BotsPageSourcesBuilder {
        <BotsPageSourcesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsPageSourcesBuilder {
    active_trades: Option<GlobalBotTradesPageSource>,
    balance_changes: Option<BotsBalanceChangesPageSource>,
    bots: Option<BotsListPageSource>,
    completed_trades: Option<GlobalBotTradesPageSource>,
    logs: Option<BotsLogsPageSource>,
    sources: Option<WatchlistSourcePageSources>,
    stats: Option<BotsStatsPageSource>,
    wallets: Option<FixedPageSource>,
}

impl BotsPageSourcesBuilder {
    pub fn active_trades(mut self, value: GlobalBotTradesPageSource) -> Self {
        self.active_trades = Some(value);
        self
    }

    pub fn balance_changes(mut self, value: BotsBalanceChangesPageSource) -> Self {
        self.balance_changes = Some(value);
        self
    }

    pub fn bots(mut self, value: BotsListPageSource) -> Self {
        self.bots = Some(value);
        self
    }

    pub fn completed_trades(mut self, value: GlobalBotTradesPageSource) -> Self {
        self.completed_trades = Some(value);
        self
    }

    pub fn logs(mut self, value: BotsLogsPageSource) -> Self {
        self.logs = Some(value);
        self
    }

    pub fn sources(mut self, value: WatchlistSourcePageSources) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn stats(mut self, value: BotsStatsPageSource) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn wallets(mut self, value: FixedPageSource) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotsPageSources`].
    pub fn build(self) -> Result<BotsPageSources, BuildError> {
        Ok(BotsPageSources {
            active_trades: self.active_trades,
            balance_changes: self.balance_changes,
            bots: self.bots,
            completed_trades: self.completed_trades,
            logs: self.logs,
            sources: self.sources,
            stats: self.stats,
            wallets: self.wallets,
        })
    }
}
