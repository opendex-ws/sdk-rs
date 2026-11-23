pub use crate::prelude::*;

/// Metadata for a `SWAP_QUICK_CONFIRM` user-trade update. `affectedTradeIds` identifies the trade in `data.trade`, `removedTradeIds` is empty, and `emittedAt` is the frame emission timestamp. Refresh the affected trade rather than removing it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMeta {
    /// IDs of trades refreshed by this frame. For this update, the list contains the quick-confirmed trade ID.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time when the WebSocket frame was emitted, provided as age in seconds, a Unix epoch milliseconds, and an ISO 8601 timestamp string.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// IDs of trades removed from the represented list scope. This quick-confirmation update emits an empty list.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Always `SWAP_QUICK_CONFIRM`, identifying a Solana swap quick-confirmation update.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMetaBuilder {
        <WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_update: Option<WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_update`](WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventMeta {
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
