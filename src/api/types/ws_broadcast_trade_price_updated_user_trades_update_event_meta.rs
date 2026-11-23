pub use crate::prelude::*;

/// Metadata for a `PRICE_UPDATED` trade-list refresh, identifying the affected list scope, refreshed and removed trade IDs, and when the frame was emitted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradePriceUpdatedUserTradesUpdateEventMeta {
    /// IDs of trades whose records were refreshed in this frame. Apply the refreshed records to the list scope in `tradeScope`.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time when this trade-list update broadcast was generated. `timestamp` is Unix epoch milliseconds, `timestampStr` is an ISO 8601 timestamp, and `ageSeconds` is the nonnegative age in seconds when the frame was generated.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// IDs of trades removed from the `ACTIVE` or `COMPLETED` list scope identified by `tradeScope`.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Trade list affected by this frame: `ACTIVE` for currently active trades or `COMPLETED` for completed trades.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Always `PRICE_UPDATED`, indicating that the trade records changed because a price update was applied.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradePriceUpdatedUserTradesUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradePriceUpdatedUserTradesUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradePriceUpdatedUserTradesUpdateEventMetaBuilder {
        <WsBroadcastTradePriceUpdatedUserTradesUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradePriceUpdatedUserTradesUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<WsBroadcastTradePriceUpdatedUserTradesUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradePriceUpdatedUserTradesUpdateEventMetaBuilder {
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

    pub fn trade_scope(mut self, value: TradeWsScope) -> Self {
        self.trade_scope = Some(value);
        self
    }

    pub fn trade_update(
        mut self,
        value: WsBroadcastTradePriceUpdatedUserTradesUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradePriceUpdatedUserTradesUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradePriceUpdatedUserTradesUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradePriceUpdatedUserTradesUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradePriceUpdatedUserTradesUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_scope`](WsBroadcastTradePriceUpdatedUserTradesUpdateEventMetaBuilder::trade_scope)
    /// - [`trade_update`](WsBroadcastTradePriceUpdatedUserTradesUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradePriceUpdatedUserTradesUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradePriceUpdatedUserTradesUpdateEventMeta {
            affected_trade_ids: self
                .affected_trade_ids
                .ok_or_else(|| BuildError::missing_field("affected_trade_ids"))?,
            emitted_at: self
                .emitted_at
                .ok_or_else(|| BuildError::missing_field("emitted_at"))?,
            removed_trade_ids: self
                .removed_trade_ids
                .ok_or_else(|| BuildError::missing_field("removed_trade_ids"))?,
            trade_scope: self
                .trade_scope
                .ok_or_else(|| BuildError::missing_field("trade_scope"))?,
            trade_update: self
                .trade_update
                .ok_or_else(|| BuildError::missing_field("trade_update"))?,
        })
    }
}
