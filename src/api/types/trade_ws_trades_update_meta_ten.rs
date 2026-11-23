pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeWsTradesUpdateMetaTen {
    #[serde(flatten)]
    pub trade_ws_meta_fields_fields: TradeWsMetaFields,
    /// Identifies the affected trade-list bucket: `ACTIVE` for active trades or `COMPLETED` for completed trades. Apply the update only to that bucket. A move between buckets is represented by separate updates.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Identifies an update reporting that a trade target was updated. Its value is always `TARGET_UPDATED`; the accompanying details describe the resulting target.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: TradeWsTradesUpdateMetaTenTradeUpdate,
}

impl TradeWsTradesUpdateMetaTen {
    pub fn builder() -> TradeWsTradesUpdateMetaTenBuilder {
        <TradeWsTradesUpdateMetaTenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeWsTradesUpdateMetaTenBuilder {
    trade_ws_meta_fields_fields: Option<TradeWsMetaFields>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<TradeWsTradesUpdateMetaTenTradeUpdate>,
}

impl TradeWsTradesUpdateMetaTenBuilder {
    pub fn trade_ws_meta_fields_fields(mut self, value: TradeWsMetaFields) -> Self {
        self.trade_ws_meta_fields_fields = Some(value);
        self
    }

    pub fn trade_scope(mut self, value: TradeWsScope) -> Self {
        self.trade_scope = Some(value);
        self
    }

    pub fn trade_update(mut self, value: TradeWsTradesUpdateMetaTenTradeUpdate) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeWsTradesUpdateMetaTen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_ws_meta_fields_fields`](TradeWsTradesUpdateMetaTenBuilder::trade_ws_meta_fields_fields)
    /// - [`trade_scope`](TradeWsTradesUpdateMetaTenBuilder::trade_scope)
    /// - [`trade_update`](TradeWsTradesUpdateMetaTenBuilder::trade_update)
    pub fn build(self) -> Result<TradeWsTradesUpdateMetaTen, BuildError> {
        Ok(TradeWsTradesUpdateMetaTen {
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
