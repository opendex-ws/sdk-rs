pub use crate::prelude::*;

/// Metadata for this SWAP_FINALIZED list update, identifying the affected trade-list scope, refreshed and removed trade IDs, and the frame emission time.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMeta {
    /// Trade IDs for visible rows refreshed by this frame. Use them to identify rows to update from `data.trades`.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Time when the server emitted this WebSocket frame. Includes Unix epoch milliseconds (`timestamp`), an ISO 8601 timestamp (`timestampStr`), and the timestamp age in nonnegative seconds (`ageSeconds`).
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the list scope identified by `tradeScope`. Remove these rows from that scope when applying the update.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Trade-list scope affected by this frame: ACTIVE for active trades or COMPLETED for completed trades.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Always `SWAP_FINALIZED`, indicating that the broadcast reports completion of a trade swap.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMetaBuilder {
        <WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_scope`](WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMetaBuilder::trade_scope)
    /// - [`trade_update`](WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeSwapFinalizedUserTradesUpdateEventMeta {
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
