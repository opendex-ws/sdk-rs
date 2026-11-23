pub use crate::prelude::*;

/// Metadata identifying the affected trade-list scope, refreshed and removed trade IDs, the `BUY_CREATED` update type, and when the frame was emitted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeBuyCreatedUserTradesUpdateEventMeta {
    /// Trade IDs whose visible rows were refreshed by this update; the array may be empty.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time associated with creation of the broadcast frame. `timestamp` is Unix epoch milliseconds, `timestampStr` is an ISO 8601 UTC timestamp, and `ageSeconds` is the non-negative elapsed age in whole seconds.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the list scope represented by this update; the array may be empty.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Trade-list scope affected by this frame: `ACTIVE` for currently active trades or `COMPLETED` for completed trades.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Lifecycle identifier for the list update. This frame always uses `BUY_CREATED`, indicating that a buy trade was created.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeBuyCreatedUserTradesUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeBuyCreatedUserTradesUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeBuyCreatedUserTradesUpdateEventMetaBuilder {
        <WsBroadcastTradeBuyCreatedUserTradesUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeBuyCreatedUserTradesUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<WsBroadcastTradeBuyCreatedUserTradesUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeBuyCreatedUserTradesUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeBuyCreatedUserTradesUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeBuyCreatedUserTradesUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeBuyCreatedUserTradesUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeBuyCreatedUserTradesUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeBuyCreatedUserTradesUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_scope`](WsBroadcastTradeBuyCreatedUserTradesUpdateEventMetaBuilder::trade_scope)
    /// - [`trade_update`](WsBroadcastTradeBuyCreatedUserTradesUpdateEventMetaBuilder::trade_update)
    pub fn build(self) -> Result<WsBroadcastTradeBuyCreatedUserTradesUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeBuyCreatedUserTradesUpdateEventMeta {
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
