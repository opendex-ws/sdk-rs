pub use crate::prelude::*;

/// Metadata identifying the `SELL_SUBMITTED` lifecycle update, the trade IDs refreshed by the update, the trade IDs removed from the represented view, and when the frame was emitted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeSellSubmittedUserTradeUpdateEventMeta {
    /// IDs of trade records refreshed by this frame.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Timestamp for when the server produced this WebSocket frame. `timestamp` is Unix epoch milliseconds, `timestampStr` is ISO 8601 text, and `ageSeconds` is the nonnegative elapsed age in whole seconds when the frame is produced.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// IDs of trades removed from the represented list scope by this update.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Lifecycle represented by this frame: `SELL_SUBMITTED`, indicating that a sell swap was submitted but not necessarily confirmed or finalized.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeSellSubmittedUserTradeUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeSellSubmittedUserTradeUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeSellSubmittedUserTradeUpdateEventMetaBuilder {
        <WsBroadcastTradeSellSubmittedUserTradeUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSellSubmittedUserTradeUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_update: Option<WsBroadcastTradeSellSubmittedUserTradeUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeSellSubmittedUserTradeUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeSellSubmittedUserTradeUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSellSubmittedUserTradeUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeSellSubmittedUserTradeUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeSellSubmittedUserTradeUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeSellSubmittedUserTradeUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_update`](WsBroadcastTradeSellSubmittedUserTradeUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSellSubmittedUserTradeUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeSellSubmittedUserTradeUpdateEventMeta {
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
