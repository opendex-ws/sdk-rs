pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeWsErrorMeta {
    #[serde(flatten)]
    pub trade_ws_meta_fields_fields: TradeWsMetaFields,
    /// Event marker identifying this WebSocket metadata as a trade-update error; its value is always `TRADE_UPDATE_ERROR`.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: TradeWsErrorMetaTradeUpdate,
}

impl TradeWsErrorMeta {
    pub fn builder() -> TradeWsErrorMetaBuilder {
        <TradeWsErrorMetaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeWsErrorMetaBuilder {
    trade_ws_meta_fields_fields: Option<TradeWsMetaFields>,
    trade_update: Option<TradeWsErrorMetaTradeUpdate>,
}

impl TradeWsErrorMetaBuilder {
    pub fn trade_ws_meta_fields_fields(mut self, value: TradeWsMetaFields) -> Self {
        self.trade_ws_meta_fields_fields = Some(value);
        self
    }

    pub fn trade_update(mut self, value: TradeWsErrorMetaTradeUpdate) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeWsErrorMeta`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_ws_meta_fields_fields`](TradeWsErrorMetaBuilder::trade_ws_meta_fields_fields)
    /// - [`trade_update`](TradeWsErrorMetaBuilder::trade_update)
    pub fn build(self) -> Result<TradeWsErrorMeta, BuildError> {
        Ok(TradeWsErrorMeta {
            trade_ws_meta_fields_fields: self
                .trade_ws_meta_fields_fields
                .ok_or_else(|| BuildError::missing_field("trade_ws_meta_fields_fields"))?,
            trade_update: self
                .trade_update
                .ok_or_else(|| BuildError::missing_field("trade_update"))?,
        })
    }
}
