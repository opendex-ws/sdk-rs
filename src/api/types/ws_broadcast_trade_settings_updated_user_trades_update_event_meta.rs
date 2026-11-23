pub use crate::prelude::*;

/// Metadata for this `USER_TRADES_UPDATE` frame, identifying the `SETTINGS_UPDATED` lifecycle, the `ACTIVE` or `COMPLETED` scope represented by `data.trades`, the trade IDs refreshed or removed from that scope, and when the server emitted the frame.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMeta {
    /// IDs of trades whose visible rows were refreshed in this frame's represented trade-list scope.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    /// Timestamp for when the server emitted this WebSocket frame. `timestamp` is Unix epoch milliseconds, `timestampStr` is ISO 8601 text, and `ageSeconds` is the elapsed age measured in whole seconds and never negative.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// IDs of trades removed from the trade-list scope identified by `tradeScope`; remove these IDs from that client-side list.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// The trade-list scope represented by `data.trades`: `ACTIVE` for open or ongoing trades, or `COMPLETED` for finished trades.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Lifecycle represented by this broadcast frame; always `SETTINGS_UPDATED`.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMetaTradeUpdate,
}

impl WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMeta {
    pub fn builder() -> WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMetaBuilder {
        <WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMetaTradeUpdate>,
}

impl WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMetaBuilder {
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
        value: WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMetaTradeUpdate,
    ) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMetaBuilder::removed_trade_ids)
    /// - [`trade_scope`](WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMetaBuilder::trade_scope)
    /// - [`trade_update`](WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMetaBuilder::trade_update)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMeta, BuildError> {
        Ok(WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventMeta {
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
