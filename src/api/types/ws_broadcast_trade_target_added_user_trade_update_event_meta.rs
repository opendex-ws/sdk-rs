pub use crate::prelude::*;

/// Metadata identifying the trade lifecycle transition, affected and removed trade IDs, and when this frame was emitted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeTargetAddedUserTradeUpdateEventMeta {
    /// Trade IDs whose records are refreshed by this frame.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Server time when the metadata for this `USER_TRADE_UPDATE` broadcast was created. It includes Unix epoch milliseconds in `timestamp`, an ISO 8601 UTC value in `timestampStr`, and the nonnegative elapsed age in seconds in `ageSeconds`; `ageSeconds` may vary between responses and is zero for future timestamps.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs that the client should remove from the represented list scope.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Always `TARGET_ADDED`, identifying this frame as reporting a newly added trade target.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeTargetAddedUserTradeUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeTargetAddedUserTradeUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeTargetAddedUserTradeUpdateEventMetaBuilder {
        <WsBroadcastTradeTargetAddedUserTradeUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetAddedUserTradeUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_update: Option<WsBroadcastTradeTargetAddedUserTradeUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeTargetAddedUserTradeUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeTargetAddedUserTradeUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetAddedUserTradeUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeTargetAddedUserTradeUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeTargetAddedUserTradeUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeTargetAddedUserTradeUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_update`](WsBroadcastTradeTargetAddedUserTradeUpdateEventMetaBuilder::trade_update)
    pub fn build(self) -> Result<WsBroadcastTradeTargetAddedUserTradeUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeTargetAddedUserTradeUpdateEventMeta {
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
