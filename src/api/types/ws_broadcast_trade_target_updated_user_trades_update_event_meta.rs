pub use crate::prelude::*;

/// Identifies the `TARGET_UPDATED` lifecycle, the affected and removed trade IDs, the emission timestamp, and whether the frame represents the ACTIVE or COMPLETED trade-list scope.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMeta {
    /// Trade IDs whose records are refreshed in this frame.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time associated with this broadcast frame. The `timestamp` field is a Unix epoch milliseconds, `timestampStr` is the ISO 8601 representation, and `ageSeconds` is the non-negative elapsed age in whole seconds at message emission. For future timestamps, `ageSeconds` is 0.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the active or completed collection represented by this frame.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Identifies which user trade-list bucket this frame updates: ACTIVE or COMPLETED. Each frame updates exactly one bucket.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Lifecycle update represented by this frame; always `TARGET_UPDATED`.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMetaBuilder {
        <WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_scope`](WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMetaBuilder::trade_scope)
    /// - [`trade_update`](WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeTargetUpdatedUserTradesUpdateEventMeta {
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
