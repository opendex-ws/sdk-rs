pub use crate::prelude::*;

/// Metadata identifying the TARGET_MET lifecycle, emission time, list scope, and trade IDs refreshed or removed by this frame. Each frame represents one active or completed trade-list scope.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeTargetMetUserTradesUpdateEventMeta {
    /// Trade IDs whose records are refreshed by this frame within `tradeScope`.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Server emission time for this WebSocket frame. The object includes timestamp as Unix epoch milliseconds, `timestampStr` as its ISO 8601 representation, and `ageSeconds` as the non-negative elapsed whole-second age measured when the frame is serialized.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the collection identified by `tradeScope`.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Trade-list scope represented by this frame: ACTIVE or COMPLETED. Apply the trades and removals only to the corresponding local list. Separate updates are emitted when both scopes change.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Lifecycle change represented by this frame; always `TARGET_MET`, indicating that the configured trade target was reached.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeTargetMetUserTradesUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeTargetMetUserTradesUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeTargetMetUserTradesUpdateEventMetaBuilder {
        <WsBroadcastTradeTargetMetUserTradesUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetMetUserTradesUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<WsBroadcastTradeTargetMetUserTradesUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeTargetMetUserTradesUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeTargetMetUserTradesUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetMetUserTradesUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeTargetMetUserTradesUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeTargetMetUserTradesUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeTargetMetUserTradesUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_scope`](WsBroadcastTradeTargetMetUserTradesUpdateEventMetaBuilder::trade_scope)
    /// - [`trade_update`](WsBroadcastTradeTargetMetUserTradesUpdateEventMetaBuilder::trade_update)
    pub fn build(self) -> Result<WsBroadcastTradeTargetMetUserTradesUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeTargetMetUserTradesUpdateEventMeta {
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
