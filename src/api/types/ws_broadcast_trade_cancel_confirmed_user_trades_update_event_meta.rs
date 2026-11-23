pub use crate::prelude::*;

/// Metadata identifying the TRADE_CANCEL_CONFIRMED update, the affected and removed trade IDs, the emission time, and whether the snapshot represents active or completed trades.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMeta {
    /// Trade IDs whose records are refreshed in this frame for the indicated trade-list scope. Use these IDs to apply entries from `data.trades`.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time when the update metadata was created, provided as a ReadableTimestamp with Unix milliseconds, an ISO 8601 string, and age in seconds.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the list scope identified by `meta.tradeScope`. Remove these entries when reconciling the user’s trade list.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Identifies the represented user trade-list snapshot: ACTIVE for active trades or COMPLETED for completed trades.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Always `TRADE_CANCEL_CONFIRMED`, identifying the trade lifecycle update represented by this frame.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMetaBuilder {
        <WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_scope`](WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMetaBuilder::trade_scope)
    /// - [`trade_update`](WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeCancelConfirmedUserTradesUpdateEventMeta {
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
