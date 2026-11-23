pub use crate::prelude::*;

/// Metadata identifying the `SELL_CREATED` lifecycle update, affected and removed trade IDs, and the frame's emission timestamp.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeSellCreatedUserTradeUpdateEventMeta {
    /// IDs of trades whose visible records were refreshed in this frame. Use them to identify entries that should be updated; the array may be empty when no trade record was refreshed.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Server emission time for the frame. `timestamp` is Unix epoch milliseconds, `timestampStr` is ISO 8601 text, and `ageSeconds` is the elapsed age of that timestamp.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// IDs of trades removed from the visible trade-list scope by this update. Remove these entries from the corresponding client-side list; the array is empty when no trade is removed.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Identifies the trading lifecycle represented by this frame. Its value is always `SELL_CREATED`, indicating that a sell trade was created.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeSellCreatedUserTradeUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeSellCreatedUserTradeUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeSellCreatedUserTradeUpdateEventMetaBuilder {
        <WsBroadcastTradeSellCreatedUserTradeUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSellCreatedUserTradeUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_update: Option<WsBroadcastTradeSellCreatedUserTradeUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeSellCreatedUserTradeUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeSellCreatedUserTradeUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSellCreatedUserTradeUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeSellCreatedUserTradeUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeSellCreatedUserTradeUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeSellCreatedUserTradeUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_update`](WsBroadcastTradeSellCreatedUserTradeUpdateEventMetaBuilder::trade_update)
    pub fn build(self) -> Result<WsBroadcastTradeSellCreatedUserTradeUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeSellCreatedUserTradeUpdateEventMeta {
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
