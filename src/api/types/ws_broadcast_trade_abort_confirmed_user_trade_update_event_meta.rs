pub use crate::prelude::*;

/// Identifies a confirmed trade-abort update, the trade IDs refreshed or removed from the user's trade view, and when the server emitted the frame. The lifecycle value is always `TRADE_ABORT_CONFIRMED`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMeta {
    /// IDs of trades whose snapshots were refreshed by this frame.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time when the server emitted this update. Includes `ageSeconds`, the nonnegative elapsed time in seconds; timestamp, Unix epoch milliseconds; and `timestampStr`, the ISO 8601 representation.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// IDs of trades removed from the represented trade-list scope by this frame.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// The confirmed trade lifecycle action represented by this frame. The value is always `TRADE_ABORT_CONFIRMED`.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMetaBuilder {
        <WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_update: Option<WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_update`](WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeAbortConfirmedUserTradeUpdateEventMeta {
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
