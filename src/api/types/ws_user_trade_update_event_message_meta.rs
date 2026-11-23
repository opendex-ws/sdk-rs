pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsUserTradeUpdateEventMessageMeta {
    /// Trade IDs refreshed by this frame.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<TradeId>,
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// Trade IDs removed from the represented list scope.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<TradeId>,
    /// Concrete Trading lifecycle represented by this broadcast frame.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: WsUserTradeUpdateEventMessageMetaTradeUpdate,
}

impl WsUserTradeUpdateEventMessageMeta {
    pub fn builder() -> WsUserTradeUpdateEventMessageMetaBuilder {
        <WsUserTradeUpdateEventMessageMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserTradeUpdateEventMessageMetaBuilder {
    affected_trade_ids: Option<Vec<TradeId>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<TradeId>>,
    trade_update: Option<WsUserTradeUpdateEventMessageMetaTradeUpdate>,
}

impl WsUserTradeUpdateEventMessageMetaBuilder {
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

    pub fn trade_update(mut self, value: WsUserTradeUpdateEventMessageMetaTradeUpdate) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsUserTradeUpdateEventMessageMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](WsUserTradeUpdateEventMessageMetaBuilder::affected_trade_ids)
    /// - [`emitted_at`](WsUserTradeUpdateEventMessageMetaBuilder::emitted_at)
    /// - [`removed_trade_ids`](WsUserTradeUpdateEventMessageMetaBuilder::removed_trade_ids)
    /// - [`trade_update`](WsUserTradeUpdateEventMessageMetaBuilder::trade_update)
    pub fn build(self) -> Result<WsUserTradeUpdateEventMessageMeta, BuildError> {
        Ok(WsUserTradeUpdateEventMessageMeta {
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
