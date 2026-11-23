pub use crate::prelude::*;

/// Metadata identifying the TARGET_MET update, its emission time, and trade IDs whose records were refreshed or removed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeTargetMetUserTradeUpdateEventMeta {
    /// Trade IDs refreshed by this `TARGET_MET` update.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time associated with emission of this WebSocket frame. `timestamp` is Unix epoch milliseconds, `timestampStr` is the same time in ISO 8601 format, and `ageSeconds` is the nonnegative whole number of seconds elapsed when serialized; future timestamps have an age of 0.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the trade view represented by this update. The array is empty when no trades are removed.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Identifies this update as `TARGET_MET`, indicating that a configured trade target was reached.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeTargetMetUserTradeUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeTargetMetUserTradeUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeTargetMetUserTradeUpdateEventMetaBuilder {
        <WsBroadcastTradeTargetMetUserTradeUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetMetUserTradeUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_update: Option<WsBroadcastTradeTargetMetUserTradeUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeTargetMetUserTradeUpdateEventMetaBuilder {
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

    pub fn trade_update(
        mut self,
        value: WsBroadcastTradeTargetMetUserTradeUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetMetUserTradeUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeTargetMetUserTradeUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeTargetMetUserTradeUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeTargetMetUserTradeUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_update`](WsBroadcastTradeTargetMetUserTradeUpdateEventMetaBuilder::trade_update)
    pub fn build(self) -> Result<WsBroadcastTradeTargetMetUserTradeUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeTargetMetUserTradeUpdateEventMeta {
            affected_trade_ids: self
                .affected_trade_ids
                .ok_or_else(|| BuildError::missing_field("affected_trade_ids"))?,
            emitted_at: self
                .emitted_at
                .ok_or_else(|| BuildError::missing_field("emitted_at"))?,
            removed_trade_ids: self
                .removed_trade_ids
                .ok_or_else(|| BuildError::missing_field("removed_trade_ids"))?,
            trade_update: self
                .trade_update
                .ok_or_else(|| BuildError::missing_field("trade_update"))?,
        })
    }
}
