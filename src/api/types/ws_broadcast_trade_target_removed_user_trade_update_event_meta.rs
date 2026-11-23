pub use crate::prelude::*;

/// Metadata for this `TARGET_REMOVED` update, including trade IDs refreshed by the frame, trade IDs removed from the subscribed list scope, and the emission timestamp.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeTargetRemovedUserTradeUpdateEventMeta {
    /// Trade IDs whose current visible records are included or refreshed by this update. Use them to invalidate or reconcile cached records; removed trades are listed separately in `removedTradeIds`.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// UTC time when the trade update metadata was created. `timestamp` is the Unix epoch milliseconds, `timestampStr` is its ISO 8601 representation, and `ageSeconds` is the non-negative age in whole seconds calculated when the frame is serialized.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs no longer represented in the client’s trade-list scope after this update. Remove them from the relevant list; the array is empty when no trade is removed.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Always `TARGET_REMOVED`, indicating that a trade target was removed. The accompanying `data.detail` contains the removal action, request, and applied settings.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeTargetRemovedUserTradeUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeTargetRemovedUserTradeUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeTargetRemovedUserTradeUpdateEventMetaBuilder {
        <WsBroadcastTradeTargetRemovedUserTradeUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetRemovedUserTradeUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_update: Option<WsBroadcastTradeTargetRemovedUserTradeUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeTargetRemovedUserTradeUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeTargetRemovedUserTradeUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetRemovedUserTradeUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeTargetRemovedUserTradeUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeTargetRemovedUserTradeUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeTargetRemovedUserTradeUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_update`](WsBroadcastTradeTargetRemovedUserTradeUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeTargetRemovedUserTradeUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeTargetRemovedUserTradeUpdateEventMeta {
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
