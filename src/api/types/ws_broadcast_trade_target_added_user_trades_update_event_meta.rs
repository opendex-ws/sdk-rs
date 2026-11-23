pub use crate::prelude::*;

/// Metadata for a `TARGET_ADDED` user-trades update, including its emission timestamp, active or completed list scope, and trade IDs to refresh or remove. A single mutation may produce separate updates for the active and completed scopes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeTargetAddedUserTradesUpdateEventMeta {
    /// Trade IDs whose records are refreshed in the list represented by this frame.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time associated with this WebSocket update, populated when the trade WebSocket metadata is created. Includes the Unix epoch milliseconds (`timestamp`), the UTC time in ISO 8601 format (`timestampStr`), and the nonnegative elapsed age in whole seconds (`ageSeconds`).
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the list represented by this frame. Remove these records from the client-side list for `meta.tradeScope`.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Identifies the user-trade list this update applies to: ACTIVE for active trades or COMPLETED for completed trades. Use it to select the list or cache to reconcile with data.trades and the ID arrays.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Identifies the trading lifecycle represented by this frame; for this event, it is always `TARGET_ADDED`.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeTargetAddedUserTradesUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeTargetAddedUserTradesUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeTargetAddedUserTradesUpdateEventMetaBuilder {
        <WsBroadcastTradeTargetAddedUserTradesUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetAddedUserTradesUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<WsBroadcastTradeTargetAddedUserTradesUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeTargetAddedUserTradesUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeTargetAddedUserTradesUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetAddedUserTradesUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeTargetAddedUserTradesUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeTargetAddedUserTradesUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeTargetAddedUserTradesUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_scope`](WsBroadcastTradeTargetAddedUserTradesUpdateEventMetaBuilder::trade_scope)
    /// - [`trade_update`](WsBroadcastTradeTargetAddedUserTradesUpdateEventMetaBuilder::trade_update)
    pub fn build(self) -> Result<WsBroadcastTradeTargetAddedUserTradesUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeTargetAddedUserTradesUpdateEventMeta {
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
