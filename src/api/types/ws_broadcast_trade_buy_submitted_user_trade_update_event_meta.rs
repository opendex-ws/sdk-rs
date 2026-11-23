pub use crate::prelude::*;

/// Metadata for a `BUY_SUBMITTED` update, including the IDs of hydrated active or completed trades in the update set, IDs removed from the user’s trade set, and the time the frame was emitted.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeBuySubmittedUserTradeUpdateEventMeta {
    /// Trade IDs whose representations were refreshed by this frame. Use them to update the corresponding client-side trade state.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time when the WebSocket frame metadata was created, using the `ReadableTimestamp` format.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the list scope represented by this update. Remove them from the corresponding client-side list.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Lifecycle event represented by the frame; always `BUY_SUBMITTED`, meaning that a buy swap was submitted.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeBuySubmittedUserTradeUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeBuySubmittedUserTradeUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeBuySubmittedUserTradeUpdateEventMetaBuilder {
        <WsBroadcastTradeBuySubmittedUserTradeUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeBuySubmittedUserTradeUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_update: Option<WsBroadcastTradeBuySubmittedUserTradeUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeBuySubmittedUserTradeUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeBuySubmittedUserTradeUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeBuySubmittedUserTradeUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeBuySubmittedUserTradeUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeBuySubmittedUserTradeUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeBuySubmittedUserTradeUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_update`](WsBroadcastTradeBuySubmittedUserTradeUpdateEventMetaBuilder::trade_update)
    pub fn build(self) -> Result<WsBroadcastTradeBuySubmittedUserTradeUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeBuySubmittedUserTradeUpdateEventMeta {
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
