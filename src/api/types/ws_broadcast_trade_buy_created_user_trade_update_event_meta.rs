pub use crate::prelude::*;

/// Metadata for this authenticated user WebSocket frame, identifying the `BUY_CREATED` update, when it was emitted, and which trade IDs were refreshed or removed from the user's trade view.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeBuyCreatedUserTradeUpdateEventMeta {
    /// Trade IDs whose representations were refreshed by this frame. The array may be empty.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Server time associated with preparing this trade-update frame, which may precede WebSocket delivery. The value includes Unix epoch milliseconds, an ISO 8601 timestamp for the same instant, and its non-negative age in whole seconds when the frame is serialized.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the represented list scope. The array may be empty.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Identifies the trade lifecycle update carried by this frame. It is always `BUY_CREATED`.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeBuyCreatedUserTradeUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeBuyCreatedUserTradeUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeBuyCreatedUserTradeUpdateEventMetaBuilder {
        <WsBroadcastTradeBuyCreatedUserTradeUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeBuyCreatedUserTradeUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_update: Option<WsBroadcastTradeBuyCreatedUserTradeUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeBuyCreatedUserTradeUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeBuyCreatedUserTradeUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeBuyCreatedUserTradeUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeBuyCreatedUserTradeUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeBuyCreatedUserTradeUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeBuyCreatedUserTradeUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_update`](WsBroadcastTradeBuyCreatedUserTradeUpdateEventMetaBuilder::trade_update)
    pub fn build(self) -> Result<WsBroadcastTradeBuyCreatedUserTradeUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeBuyCreatedUserTradeUpdateEventMeta {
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
