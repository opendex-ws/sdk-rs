pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeWsTradesUpdateMetaThirteen {
    #[serde(flatten)]
    pub trade_ws_meta_fields_fields: TradeWsMetaFields,
    /// Identifies the trade collection represented by the update: `ACTIVE` for active trades or `COMPLETED` for completed trades. Active-scope updates may also include completed or removed trade IDs in `removedTradeIds`.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Always `TRADE_CANCEL_CONFIRMED`, confirming that tracking for the affected trades has stopped. Remove any IDs in `removedTradeIds` from the client view; the accompanying detail reports `CANCEL` or `ABORT_ALL` and sets `trackingStopped` to `true`.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: TradeWsTradesUpdateMetaThirteenTradeUpdate,
}

impl TradeWsTradesUpdateMetaThirteen {
    pub fn builder() -> TradeWsTradesUpdateMetaThirteenBuilder {
        <TradeWsTradesUpdateMetaThirteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeWsTradesUpdateMetaThirteenBuilder {
    trade_ws_meta_fields_fields: Option<TradeWsMetaFields>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<TradeWsTradesUpdateMetaThirteenTradeUpdate>,
}

impl TradeWsTradesUpdateMetaThirteenBuilder {
    pub fn trade_ws_meta_fields_fields(mut self, value: TradeWsMetaFields) -> Self {
        self.trade_ws_meta_fields_fields = Some(value);
        self
    }

    pub fn trade_scope(mut self, value: TradeWsScope) -> Self {
        self.trade_scope = Some(value);
        self
    }

    pub fn trade_update(mut self, value: TradeWsTradesUpdateMetaThirteenTradeUpdate) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeWsTradesUpdateMetaThirteen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_ws_meta_fields_fields`](TradeWsTradesUpdateMetaThirteenBuilder::trade_ws_meta_fields_fields)
    /// - [`trade_scope`](TradeWsTradesUpdateMetaThirteenBuilder::trade_scope)
    /// - [`trade_update`](TradeWsTradesUpdateMetaThirteenBuilder::trade_update)
    pub fn build(self) -> Result<TradeWsTradesUpdateMetaThirteen, BuildError> {
        Ok(TradeWsTradesUpdateMetaThirteen {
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
