pub use crate::prelude::*;

/// Metadata for this user trade-list refresh, including the `SELL_SUBMITTED` lifecycle update, refreshed and removed trade IDs, represented trade-list scope, and frame emission time.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeSellSubmittedUserTradesUpdateEventMeta {
    /// Trade IDs whose rows are refreshed in the list scope represented by this frame.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time when the server emitted this frame. The timestamp is provided as Unix epoch milliseconds, ISO 8601 text, and age in seconds.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the list scope identified by `tradeScope`; remove these IDs from the corresponding client-side list.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Scope represented by `data.trades`: `ACTIVE` for open or ongoing trades, or `COMPLETED` for finished trades.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Lifecycle represented by this frame: `SELL_SUBMITTED`.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeSellSubmittedUserTradesUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeSellSubmittedUserTradesUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeSellSubmittedUserTradesUpdateEventMetaBuilder {
        <WsBroadcastTradeSellSubmittedUserTradesUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSellSubmittedUserTradesUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<WsBroadcastTradeSellSubmittedUserTradesUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeSellSubmittedUserTradesUpdateEventMetaBuilder {
    pub fn affected_trade_ids(mut self, value: Vec<TradeId>) -> Self {
        self.affected_trade_ids = Some(value);
        self
    }

    pub fn emitted_at(mut self, value: ReadableTimestamp) -> Self {
        self.emitted_at = Some(value);
        self
    }

    pub fn removed_trade_ids(mut self, value: Vec<TradeId>) -> Self {
        self.removed_trade_ids = Some(value);
        self
    }

    pub fn trade_scope(mut self, value: TradeWsScope) -> Self {
        self.trade_scope = Some(value);
        self
    }

    pub fn trade_update(
        mut self,
        value: WsBroadcastTradeSellSubmittedUserTradesUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSellSubmittedUserTradesUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeSellSubmittedUserTradesUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeSellSubmittedUserTradesUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeSellSubmittedUserTradesUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_scope`](WsBroadcastTradeSellSubmittedUserTradesUpdateEventMetaBuilder::trade_scope)
    /// - [`trade_update`](WsBroadcastTradeSellSubmittedUserTradesUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSellSubmittedUserTradesUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeSellSubmittedUserTradesUpdateEventMeta {
            affected_trade_ids: self
                .affected_trade_ids
                .ok_or_else(|| BuildError::missing_field("affected_trade_ids"))?,
            emitted_at: self
                .emitted_at
                .ok_or_else(|| BuildError::missing_field("emitted_at"))?,
            removed_trade_ids: self
                .removed_trade_ids
                .ok_or_else(|| BuildError::missing_field("removed_trade_ids"))?,
            trade_scope: self
                .trade_scope
                .ok_or_else(|| BuildError::missing_field("trade_scope"))?,
            trade_update: self
                .trade_update
                .ok_or_else(|| BuildError::missing_field("trade_update"))?,
        })
    }
}
