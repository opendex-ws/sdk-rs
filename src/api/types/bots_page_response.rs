pub use crate::prelude::*;

/// Authenticated bots-page response containing the user's bots, statistics, source catalogs, wallets, active and completed trades, logs, balance changes, and failure metadata. Successful responses always include `sources` and `meta`; independently loaded sections may be `null` when their sub-request fails.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BotsPageResponse {
    /// Cursor-paginated active trades from the user's bots, or `null` when the sub-request fails. See `meta.sourceFailures`.
    #[serde(rename = "activeTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_trades: Option<ActiveTradesResponse>,
    /// Cursor-paginated balance changes for the user's bots, or `null` when the sub-request fails. See `meta.sourceFailures`.
    #[serde(rename = "balanceChanges")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_changes: Option<BotBalanceChangesResponse>,
    /// Cursor-paginated bots for the user, or `null` when the sub-request fails. See `meta.sourceFailures`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bots: Option<BotsResponse>,
    /// Cursor-paginated completed trades from the user's bots, or `null` when the sub-request fails. See `meta.sourceFailures`.
    #[serde(rename = "completedTrades")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_trades: Option<CompletedTradesResponse>,
    /// Cursor-paginated logs for the user's bots, or `null` when the sub-request fails. See `meta.sourceFailures`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logs: Option<BotLogsResponse>,
    /// Sub-requests that failed, each with a reason and whether retrying may help. Pagination lives on the sections themselves.
    pub meta: PageMeta,
    /// Source catalogs for `all`, `callers`, `tg`, `lists`, and `wallets`. Each loads on its own and is `null` when it fails.
    pub sources: WatchlistSourcesPageFamily,
    /// Totals across the user's bots: profit, bought, sold, fees, wins, losses, and trade count. `null` when the sub-request fails.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stats: Option<BotStats>,
    /// The user's wallets and their assets, or `null` when the sub-request fails. See `meta.sourceFailures`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallets: Option<UserWalletsResponse>,
}

impl BotsPageResponse {
    pub fn builder() -> BotsPageResponseBuilder {
        <BotsPageResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BotsPageResponseBuilder {
    active_trades: Option<ActiveTradesResponse>,
    balance_changes: Option<BotBalanceChangesResponse>,
    bots: Option<BotsResponse>,
    completed_trades: Option<CompletedTradesResponse>,
    logs: Option<BotLogsResponse>,
    meta: Option<PageMeta>,
    sources: Option<WatchlistSourcesPageFamily>,
    stats: Option<BotStats>,
    wallets: Option<UserWalletsResponse>,
}

impl BotsPageResponseBuilder {
    pub fn active_trades(mut self, value: ActiveTradesResponse) -> Self {
        self.active_trades = Some(value);
        self
    }

    pub fn balance_changes(mut self, value: BotBalanceChangesResponse) -> Self {
        self.balance_changes = Some(value);
        self
    }

    pub fn bots(mut self, value: BotsResponse) -> Self {
        self.bots = Some(value);
        self
    }

    pub fn completed_trades(mut self, value: CompletedTradesResponse) -> Self {
        self.completed_trades = Some(value);
        self
    }

    pub fn logs(mut self, value: BotLogsResponse) -> Self {
        self.logs = Some(value);
        self
    }

    pub fn meta(mut self, value: PageMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn sources(mut self, value: WatchlistSourcesPageFamily) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn stats(mut self, value: BotStats) -> Self {
        self.stats = Some(value);
        self
    }

    pub fn wallets(mut self, value: UserWalletsResponse) -> Self {
        self.wallets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BotsPageResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`meta`](BotsPageResponseBuilder::meta)
    /// - [`sources`](BotsPageResponseBuilder::sources)
    pub fn build(self) -> Result<BotsPageResponse, BuildError> {
        Ok(BotsPageResponse {
            active_trades: self.active_trades,
            balance_changes: self.balance_changes,
            bots: self.bots,
            completed_trades: self.completed_trades,
            logs: self.logs,
            meta: self.meta.ok_or_else(|| BuildError::missing_field("meta"))?,
            sources: self
                .sources
                .ok_or_else(|| BuildError::missing_field("sources"))?,
            stats: self.stats,
            wallets: self.wallets,
        })
    }
}
