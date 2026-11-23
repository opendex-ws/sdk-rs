pub use crate::prelude::*;

/// Source descriptors for the data categories included in an authenticated `page:bots` WebSocket subscription. An omitted or `null` entry means no descriptor is available for that category.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BotsPageSourceStates {
    /// Descriptor for the `bots:trades:active` window containing active bot trades, including subscribed-window state when available. If omitted or `null`, no descriptor is available; check `sourceFailures` for a preparation failure.
    #[serde(rename = "activeTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_trades: Option<PageSourceDescriptor>,
    /// Descriptor for the `bots:balance-changes` window containing bot balance changes, including subscribed-window state when available. If omitted or `null`, no descriptor is available; check `sourceFailures` for a preparation failure.
    #[serde(rename = "balanceChanges")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_changes: Option<PageSourceDescriptor>,
    /// Descriptor for the `bots:list` window containing the bots list, including subscribed-window state when available. If omitted or `null`, no descriptor is available; check `sourceFailures` for a preparation failure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bots: Option<PageSourceDescriptor>,
    /// Descriptor for the `bots:trades:completed` window containing completed bot trades, including subscribed-window state when available. If omitted or `null`, no descriptor is available; check `sourceFailures` for a preparation failure.
    #[serde(rename = "completedTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_trades: Option<PageSourceDescriptor>,
    /// Descriptor for the `bots:logs` window containing bot logs, including subscribed-window state when available. If omitted or `null`, no descriptor is available; check `sourceFailures` for a preparation failure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logs: Option<PageSourceDescriptor>,
    /// Descriptors for the `all`, `callers`, `tg`, `lists`, and `wallets` bot source-family windows. An omitted or `null` member has no available descriptor; check `sourceFailures` using its nested source path for a preparation failure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<PageFamilySourceStates>,
    /// Descriptor for the bots statistics source (`bots:stats`), including subscribed-window details when available. A `null` or omitted value means no source-state descriptor is available; if source preparation fails, the descriptor is omitted and the failure is reported in `sourceFailures`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stats: Option<PageSourceDescriptor>,
    /// Descriptor for the `user:wallets` topic supplying wallet data to the bots page. It has no subscribed-window state; if omitted or `null`, no descriptor is available and `sourceFailures` may report a preparation failure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<PageSourceDescriptor>,
}

impl BotsPageSourceStates {
    pub fn builder() -> BotsPageSourceStatesBuilder {
        <BotsPageSourceStatesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsPageSourceStatesBuilder {
    active_trades: Option<PageSourceDescriptor>,
    balance_changes: Option<PageSourceDescriptor>,
    bots: Option<PageSourceDescriptor>,
    completed_trades: Option<PageSourceDescriptor>,
    logs: Option<PageSourceDescriptor>,
    sources: Option<PageFamilySourceStates>,
    stats: Option<PageSourceDescriptor>,
    wallets: Option<PageSourceDescriptor>,
}

impl BotsPageSourceStatesBuilder {
    pub fn active_trades(mut self, value: PageSourceDescriptor) -> Self {
        self.active_trades = Some(value);
        self
    }

    pub fn balance_changes(mut self, value: PageSourceDescriptor) -> Self {
        self.balance_changes = Some(value);
        self
    }

    pub fn bots(mut self, value: PageSourceDescriptor) -> Self {
        self.bots = Some(value);
        self
    }

    pub fn completed_trades(mut self, value: PageSourceDescriptor) -> Self {
        self.completed_trades = Some(value);
        self
    }

    pub fn logs(mut self, value: PageSourceDescriptor) -> Self {
        self.logs = Some(value);
        self
    }

    pub fn sources(mut self, value: PageFamilySourceStates) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn stats(mut self, value: PageSourceDescriptor) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn wallets(mut self, value: PageSourceDescriptor) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotsPageSourceStates`].
    pub fn build(self) -> Result<BotsPageSourceStates, BuildError> {
        Ok(BotsPageSourceStates {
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
