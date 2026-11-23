pub use crate::prelude::*;

/// Common metadata for trade WebSocket events. It identifies affected or removed trade IDs and records when the server emitted the event.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TradeWsMetaFields {
    /// IDs of trades affected by this WebSocket event. The array may be empty when the event does not identify a specific affected trade.
    #[serde(rename = "affectedTradeIds")]
    pub affected_trade_ids: Vec<i64>,
    /// Time when the server emitted the WebSocket event, including the Unix epoch milliseconds, its ISO 8601 representation, and the elapsed age in whole seconds. Age is never negative; future timestamps report 0.
    #[serde(rename = "emittedAt")]
    pub emitted_at: ReadableTimestamp,
    /// IDs of trades that clients should remove from the corresponding trade view because of this WebSocket event. The array may be empty.
    #[serde(rename = "removedTradeIds")]
    pub removed_trade_ids: Vec<i64>,
}

impl TradeWsMetaFields {
    pub fn builder() -> TradeWsMetaFieldsBuilder {
        <TradeWsMetaFieldsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeWsMetaFieldsBuilder {
    affected_trade_ids: Option<Vec<i64>>,
    emitted_at: Option<ReadableTimestamp>,
    removed_trade_ids: Option<Vec<i64>>,
}

impl TradeWsMetaFieldsBuilder {
    pub fn affected_trade_ids(mut self, value: Vec<i64>) -> Self {
        self.affected_trade_ids = Some(value);
        self
    }

    pub fn emitted_at(mut self, value: ReadableTimestamp) -> Self {
        self.emitted_at = Some(value);
        self
    }

    pub fn removed_trade_ids(mut self, value: Vec<i64>) -> Self {
        self.removed_trade_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeWsMetaFields`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_trade_ids`](TradeWsMetaFieldsBuilder::affected_trade_ids)
    /// - [`emitted_at`](TradeWsMetaFieldsBuilder::emitted_at)
    /// - [`removed_trade_ids`](TradeWsMetaFieldsBuilder::removed_trade_ids)
    pub fn build(self) -> Result<TradeWsMetaFields, BuildError> {
        Ok(TradeWsMetaFields {
            affected_trade_ids: self
                .affected_trade_ids
                .ok_or_else(|| BuildError::missing_field("affected_trade_ids"))?,
            emitted_at: self
                .emitted_at
                .ok_or_else(|| BuildError::missing_field("emitted_at"))?,
            removed_trade_ids: self
                .removed_trade_ids
                .ok_or_else(|| BuildError::missing_field("removed_trade_ids"))?,
        })
    }
}
