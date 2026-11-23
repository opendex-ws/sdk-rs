pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeWsTradesUpdateMetaEleven {
    #[serde(flatten)]
    pub trade_ws_meta_fields_fields: TradeWsMetaFields,
    /// Identifies the affected trade-list bucket: `ACTIVE` for active trades or `COMPLETED` for completed trades. Apply the accompanying changes and removals only to that bucket. A move between buckets generates separate updates.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Always `TARGET_REMOVED`; the accompanying detail identifies the removed target. Remove the affected trade IDs in `removedTradeIds` from the client view.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: TradeWsTradesUpdateMetaElevenTradeUpdate,
}

impl TradeWsTradesUpdateMetaEleven {
    pub fn builder() -> TradeWsTradesUpdateMetaElevenBuilder {
        <TradeWsTradesUpdateMetaElevenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeWsTradesUpdateMetaElevenBuilder {
    trade_ws_meta_fields_fields: Option<TradeWsMetaFields>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<TradeWsTradesUpdateMetaElevenTradeUpdate>,
}

impl TradeWsTradesUpdateMetaElevenBuilder {
    pub fn trade_ws_meta_fields_fields(mut self, value: TradeWsMetaFields) -> Self {
        self.trade_ws_meta_fields_fields = Some(value);
        self
    }

    pub fn trade_scope(mut self, value: TradeWsScope) -> Self {
        self.trade_scope = Some(value);
        self
    }

    pub fn trade_update(mut self, value: TradeWsTradesUpdateMetaElevenTradeUpdate) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeWsTradesUpdateMetaEleven`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_ws_meta_fields_fields`](TradeWsTradesUpdateMetaElevenBuilder::trade_ws_meta_fields_fields)
    /// - [`trade_scope`](TradeWsTradesUpdateMetaElevenBuilder::trade_scope)
    /// - [`trade_update`](TradeWsTradesUpdateMetaElevenBuilder::trade_update)
    pub fn build(self) -> Result<TradeWsTradesUpdateMetaEleven, BuildError> {
        Ok(TradeWsTradesUpdateMetaEleven {
            trade_ws_meta_fields_fields: self
                .trade_ws_meta_fields_fields
                .ok_or_else(|| BuildError::missing_field("trade_ws_meta_fields_fields"))?,
            trade_scope: self
                .trade_scope
                .ok_or_else(|| BuildError::missing_field("trade_scope"))?,
            trade_update: self
                .trade_update
                .ok_or_else(|| BuildError::missing_field("trade_update"))?,
        })
    }
}
