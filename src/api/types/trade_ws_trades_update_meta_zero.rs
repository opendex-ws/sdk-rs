pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeWsTradesUpdateMetaZero {
    #[serde(flatten)]
    pub trade_ws_meta_fields_fields: TradeWsMetaFields,
    /// List affected by this update: `ACTIVE` for active trades or `COMPLETED` for completed trades.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Event code for creation of a buy trade: `BUY_CREATED`.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: TradeWsTradesUpdateMetaZeroTradeUpdate,
}

impl TradeWsTradesUpdateMetaZero {
    pub fn builder() -> TradeWsTradesUpdateMetaZeroBuilder {
        <TradeWsTradesUpdateMetaZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeWsTradesUpdateMetaZeroBuilder {
    trade_ws_meta_fields_fields: Option<TradeWsMetaFields>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<TradeWsTradesUpdateMetaZeroTradeUpdate>,
}

impl TradeWsTradesUpdateMetaZeroBuilder {
    pub fn trade_ws_meta_fields_fields(mut self, value: TradeWsMetaFields) -> Self {
        self.trade_ws_meta_fields_fields = Some(value);
        self
    }

    pub fn trade_scope(mut self, value: TradeWsScope) -> Self {
        self.trade_scope = Some(value);
        self
    }

    pub fn trade_update(mut self, value: TradeWsTradesUpdateMetaZeroTradeUpdate) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeWsTradesUpdateMetaZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_ws_meta_fields_fields`](TradeWsTradesUpdateMetaZeroBuilder::trade_ws_meta_fields_fields)
    /// - [`trade_scope`](TradeWsTradesUpdateMetaZeroBuilder::trade_scope)
    /// - [`trade_update`](TradeWsTradesUpdateMetaZeroBuilder::trade_update)
    pub fn build(self) -> Result<TradeWsTradesUpdateMetaZero, BuildError> {
        Ok(TradeWsTradesUpdateMetaZero {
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
