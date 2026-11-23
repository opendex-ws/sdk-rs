pub use crate::prelude::*;

/// Metadata identifying the `BUY_SUBMITTED` update, its emission time, refreshed and removed trade IDs, and the affected `ACTIVE` or `COMPLETED` list scope.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeBuySubmittedUserTradesUpdateEventMeta {
    /// Trade IDs whose visible rows are refreshed by this frame within the represented scope.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Timestamp indicating when the server emitted this WebSocket update.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the user-trade list bucket identified by `tradeScope`. The array is empty when no rows were removed.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Identifies the single user trade-list bucket affected by this update: `ACTIVE` or `COMPLETED`. Apply `data.trades` and `removedTradeIds` only to that bucket.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Always `BUY_SUBMITTED`, indicating that the associated buy swap has been submitted.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeBuySubmittedUserTradesUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeBuySubmittedUserTradesUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeBuySubmittedUserTradesUpdateEventMetaBuilder {
        <WsBroadcastTradeBuySubmittedUserTradesUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeBuySubmittedUserTradesUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<WsBroadcastTradeBuySubmittedUserTradesUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeBuySubmittedUserTradesUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeBuySubmittedUserTradesUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeBuySubmittedUserTradesUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeBuySubmittedUserTradesUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeBuySubmittedUserTradesUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeBuySubmittedUserTradesUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_scope`](WsBroadcastTradeBuySubmittedUserTradesUpdateEventMetaBuilder::trade_scope)
    /// - [`trade_update`](WsBroadcastTradeBuySubmittedUserTradesUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeBuySubmittedUserTradesUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeBuySubmittedUserTradesUpdateEventMeta {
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
