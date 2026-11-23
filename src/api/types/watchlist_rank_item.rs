pub use crate::prelude::*;

/// Performance summary for one watchlist source over a ranking timeframe.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WatchlistRankItem {
    #[serde(flatten)]
    pub watchlist_rank_item_base_fields: WatchlistRankItemBase,
    pub automation: TradeAutomation,
    /// Identity of the ranked source. Use `type` to tell the source family.
    pub source: WatchlistSourceIdentity,
}

impl WatchlistRankItem {
    pub fn builder() -> WatchlistRankItemBuilder {
        <WatchlistRankItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistRankItemBuilder {
    watchlist_rank_item_base_fields: Option<WatchlistRankItemBase>,
    automation: Option<TradeAutomation>,
    source: Option<WatchlistSourceIdentity>,
}

impl WatchlistRankItemBuilder {
    pub fn watchlist_rank_item_base_fields(mut self, value: WatchlistRankItemBase) -> Self {
        self.watchlist_rank_item_base_fields = Some(value);
        self
    }

    pub fn automation(mut self, value: TradeAutomation) -> Self {
        self.automation = Some(value);
        self
    }

    pub fn source(mut self, value: WatchlistSourceIdentity) -> Self {
        self.source = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WatchlistRankItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`watchlist_rank_item_base_fields`](WatchlistRankItemBuilder::watchlist_rank_item_base_fields)
    /// - [`automation`](WatchlistRankItemBuilder::automation)
    /// - [`source`](WatchlistRankItemBuilder::source)
    pub fn build(self) -> Result<WatchlistRankItem, BuildError> {
        Ok(WatchlistRankItem {
            watchlist_rank_item_base_fields: self
                .watchlist_rank_item_base_fields
                .ok_or_else(|| BuildError::missing_field("watchlist_rank_item_base_fields"))?,
            automation: self
                .automation
                .ok_or_else(|| BuildError::missing_field("automation"))?,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
        })
    }
}
