pub use crate::prelude::*;

/// Metadata for this `SELL_CREATED` user-trades update, identifying the active or completed list scope, refreshed and removed trade IDs, and the server emission timestamp.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeSellCreatedUserTradesUpdateEventMeta {
    /// Trade IDs whose rows are included in `data.trades` for the `tradeScope` bucket. Refresh those records when processing the frame.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Timestamp for when the server emitted this WebSocket frame. `timestamp` is Unix epoch milliseconds, `timestampStr` is the same instant in ISO 8601 text, and `ageSeconds` is the non-negative elapsed age in whole seconds when the frame is emitted.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs to remove from the client-side list for the `tradeScope` bucket. Apply these removals even when `data.trades` has no replacement rows.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// The trade-list scope represented by `data.trades`: `ACTIVE` for open or ongoing trades, or `COMPLETED` for finished trades.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Lifecycle discriminator for this list refresh; always `SELL_CREATED`, indicating that a sell trade was created.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeSellCreatedUserTradesUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeSellCreatedUserTradesUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeSellCreatedUserTradesUpdateEventMetaBuilder {
        <WsBroadcastTradeSellCreatedUserTradesUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSellCreatedUserTradesUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<WsBroadcastTradeSellCreatedUserTradesUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeSellCreatedUserTradesUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeSellCreatedUserTradesUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSellCreatedUserTradesUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeSellCreatedUserTradesUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeSellCreatedUserTradesUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeSellCreatedUserTradesUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_scope`](WsBroadcastTradeSellCreatedUserTradesUpdateEventMetaBuilder::trade_scope)
    /// - [`trade_update`](WsBroadcastTradeSellCreatedUserTradesUpdateEventMetaBuilder::trade_update)
    pub fn build(self) -> Result<WsBroadcastTradeSellCreatedUserTradesUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeSellCreatedUserTradesUpdateEventMeta {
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
