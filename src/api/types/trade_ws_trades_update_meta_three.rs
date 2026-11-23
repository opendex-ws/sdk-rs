pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeWsTradesUpdateMetaThree {
    #[serde(flatten)]
    pub trade_ws_meta_fields_fields: TradeWsMetaFields,
    /// List affected by this update: `ACTIVE` for active trades or `COMPLETED` for completed trades.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Event code for submission of a sell swap: `SELL_SUBMITTED`.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: TradeWsTradesUpdateMetaThreeTradeUpdate,
}

impl TradeWsTradesUpdateMetaThree {
    pub fn builder() -> TradeWsTradesUpdateMetaThreeBuilder {
        <TradeWsTradesUpdateMetaThreeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeWsTradesUpdateMetaThreeBuilder {
    trade_ws_meta_fields_fields: Option<TradeWsMetaFields>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<TradeWsTradesUpdateMetaThreeTradeUpdate>,
}

impl TradeWsTradesUpdateMetaThreeBuilder {
    pub fn trade_ws_meta_fields_fields(mut self, value: TradeWsMetaFields) -> Self {
        self.trade_ws_meta_fields_fields = Some(value);
        self
    }

    pub fn trade_scope(mut self, value: TradeWsScope) -> Self {
        self.trade_scope = Some(value);
        self
    }

    pub fn trade_update(mut self, value: TradeWsTradesUpdateMetaThreeTradeUpdate) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeWsTradesUpdateMetaThree`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_ws_meta_fields_fields`](TradeWsTradesUpdateMetaThreeBuilder::trade_ws_meta_fields_fields)
    /// - [`trade_scope`](TradeWsTradesUpdateMetaThreeBuilder::trade_scope)
    /// - [`trade_update`](TradeWsTradesUpdateMetaThreeBuilder::trade_update)
    pub fn build(self) -> Result<TradeWsTradesUpdateMetaThree, BuildError> {
        Ok(TradeWsTradesUpdateMetaThree {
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
