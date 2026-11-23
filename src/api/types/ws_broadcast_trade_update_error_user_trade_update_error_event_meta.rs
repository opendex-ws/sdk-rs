pub use crate::prelude::*;

/// Metadata for this failed trade-update broadcast, including the TRADE_UPDATE_ERROR lifecycle, related trade IDs, any removed trade IDs, and the emission time.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMeta {
    /// Trade IDs whose current user-trade state should be refreshed in response to this frame. The array may be empty.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time when the server emitted this error frame, represented by a Unix epoch milliseconds, an ISO 8601 string, and the timestamp age in seconds.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the represented user-trade list scope. The array may be empty.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Fixed lifecycle value `TRADE_UPDATE_ERROR` identifying the failed trade update represented by this frame.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMetaTradeUpdate,
}

impl WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMeta {
    pub fn builder() -> WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMetaBuilder {
        <WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_update: Option<WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMetaTradeUpdate>,
}

impl WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMetaBuilder {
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
        value: WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMetaBuilder::removed_trade_ids)
    /// - [`trade_update`](WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMeta, BuildError> {
        Ok(WsBroadcastTradeUpdateErrorUserTradeUpdateErrorEventMeta {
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
