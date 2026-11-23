pub use crate::prelude::*;

/// Metadata for a confirmed trade-abort update. The lifecycle action is `TRADE_ABORT_CONFIRMED`; the metadata identifies refreshed and removed trade IDs, whether the update applies to active or completed trades, and when it was emitted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMeta {
    /// Trade IDs whose entries are refreshed or otherwise affected by this frame.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time when the server emitted this update, provided as Unix epoch milliseconds, an ISO 8601 string, and a non-negative age in seconds.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the ACTIVE or COMPLETED list represented by `tradeScope`.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Indicates whether this update applies to the active-trades or completed-trades list. The value is `ACTIVE` or `COMPLETED`.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Identifies the confirmed trade lifecycle action represented by this frame. This value is `TRADE_ABORT_CONFIRMED`.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMetaBuilder {
        <WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_scope`](WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMetaBuilder::trade_scope)
    /// - [`trade_update`](WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeAbortConfirmedUserTradesUpdateEventMeta {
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
