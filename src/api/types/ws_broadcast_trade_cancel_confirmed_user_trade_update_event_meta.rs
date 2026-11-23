pub use crate::prelude::*;

/// Metadata identifying the confirmed cancellation lifecycle, affected and removed trade IDs, and the server emission time. For this hidden update, `affectedTradeIds` is empty and `removedTradeIds` identifies canceled trades removed from the represented user-trade view.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMeta {
    /// Trade IDs refreshed by this frame; this hidden cancellation update always sends an empty array.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// UTC server time when the broadcast was emitted. `timestamp` is Unix epoch milliseconds, `timestampStr` is an ISO 8601/ISO 8601 string, and `ageSeconds` is the nonnegative whole-second age relative to the server time when the frame is emitted.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs canceled and removed from the represented user-trade view.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Always identifies the represented Trading lifecycle as `TRADE_CANCEL_CONFIRMED`.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMetaBuilder {
        <WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_update: Option<WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_update`](WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeCancelConfirmedUserTradeUpdateEventMeta {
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
