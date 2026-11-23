pub use crate::prelude::*;

/// Metadata identifying this target-updated lifecycle, the trade IDs refreshed or removed by the frame, and its emission time.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMeta {
    /// Trade IDs whose records were refreshed by this frame. Use them to update matching entries in the represented trade list.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time when the server emitted this frame, provided as Unix epoch milliseconds, an ISO 8601/ISO 8601 timestamp string, and a non-negative elapsed age in seconds. Future timestamps have an age of 0 seconds.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the represented trade-list scope by this update. Remove matching entries from the local list when present.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Lifecycle change represented by this frame; always TARGET_UPDATED, indicating that a trade target was updated.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMetaBuilder {
        <WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_update: Option<WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_update`](WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeTargetUpdatedUserTradeUpdateEventMeta {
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
