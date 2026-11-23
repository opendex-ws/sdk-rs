pub use crate::prelude::*;

/// Metadata for this user's `SWAP_CONFIRMED` trade update, including the lifecycle marker, trade IDs to refresh or remove, and the server emission timestamp.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMeta {
    /// IDs of trades whose snapshots are refreshed by this frame.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Server emission time for this frame. `timestamp` is Unix epoch milliseconds, `timestampStr` is ISO 8601 text, and `ageSeconds` is the elapsed age in seconds when serialized.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// IDs of trades removed from the represented trade-list scope by this update.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Lifecycle update type. Always `SWAP_CONFIRMED`.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMetaBuilder {
        <WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_update: Option<WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_update`](WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeSwapConfirmedUserTradeUpdateEventMeta {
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
