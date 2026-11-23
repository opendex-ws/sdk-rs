pub use crate::prelude::*;

/// Metadata for this `TARGET_REMOVED` update, identifying refreshed and removed trades, the represented `ACTIVE` or `COMPLETED` list, and when the frame was emitted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeTargetRemovedUserTradesUpdateEventMeta {
    /// IDs of trades whose refreshed records are included in this frame's trades array.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time at which the server emitted this frame. The value includes a Unix epoch milliseconds, an ISO 8601 timestamp, and a non-negative age in whole seconds calculated when the value is serialized; future timestamps produce an age of zero.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// IDs of trades removed from the list identified by `tradeScope`; remove these records from the corresponding client-side list.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Trade-list scope represented by this frame: `ACTIVE` for active trades or `COMPLETED` for completed trades.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Lifecycle update type; for this frame it is always `TARGET_REMOVED`.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeTargetRemovedUserTradesUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeTargetRemovedUserTradesUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeTargetRemovedUserTradesUpdateEventMetaBuilder {
        <WsBroadcastTradeTargetRemovedUserTradesUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetRemovedUserTradesUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<WsBroadcastTradeTargetRemovedUserTradesUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeTargetRemovedUserTradesUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeTargetRemovedUserTradesUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetRemovedUserTradesUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeTargetRemovedUserTradesUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeTargetRemovedUserTradesUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeTargetRemovedUserTradesUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_scope`](WsBroadcastTradeTargetRemovedUserTradesUpdateEventMetaBuilder::trade_scope)
    /// - [`trade_update`](WsBroadcastTradeTargetRemovedUserTradesUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeTargetRemovedUserTradesUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeTargetRemovedUserTradesUpdateEventMeta {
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
