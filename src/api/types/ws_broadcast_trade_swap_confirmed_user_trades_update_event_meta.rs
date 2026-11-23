pub use crate::prelude::*;

/// Metadata for this swap-confirmed trade-list update, identifying the list scope, lifecycle, affected and removed trade IDs, and emission time.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMeta {
    /// Trade IDs whose records were refreshed by this frame. The array may be empty.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time at which the server emitted this frame. The value includes Unix epoch milliseconds, an ISO 8601 string, and non-negative elapsed whole seconds since the timestamp; the age is clamped at zero for future timestamps.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the list identified by `tradeScope`. The array may be empty.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Scope of the trades in `data.trades`: `ACTIVE` for open or ongoing trades, or `COMPLETED` for finished trades.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Identifies the trading lifecycle represented by this frame. Its value is `SWAP_CONFIRMED`.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMetaBuilder {
        <WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_scope`](WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMetaBuilder::trade_scope)
    /// - [`trade_update`](WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeSwapConfirmedUserTradesUpdateEventMeta {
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
