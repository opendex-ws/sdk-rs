pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeWsUpdateMetaTwelve {
    #[serde(flatten)]
    pub trade_ws_meta_fields_fields: TradeWsMetaFields,
    /// The literal value `SWAP_QUICK_CONFIRM`, identifying a WebSocket user-trade update for a Solana swap quick confirmation.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: TradeWsUpdateMetaTwelveTradeUpdate,
}

impl TradeWsUpdateMetaTwelve {
    pub fn builder() -> TradeWsUpdateMetaTwelveBuilder {
        <TradeWsUpdateMetaTwelveBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeWsUpdateMetaTwelveBuilder {
    trade_ws_meta_fields_fields: Option<TradeWsMetaFields>,
    trade_update: Option<TradeWsUpdateMetaTwelveTradeUpdate>,
}

impl TradeWsUpdateMetaTwelveBuilder {
    pub fn trade_ws_meta_fields_fields(mut self, value: TradeWsMetaFields) -> Self {
        self.trade_ws_meta_fields_fields = Some(value);
        self
    }

    pub fn trade_update(mut self, value: TradeWsUpdateMetaTwelveTradeUpdate) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeWsUpdateMetaTwelve`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_ws_meta_fields_fields`](TradeWsUpdateMetaTwelveBuilder::trade_ws_meta_fields_fields)
    /// - [`trade_update`](TradeWsUpdateMetaTwelveBuilder::trade_update)
    pub fn build(self) -> Result<TradeWsUpdateMetaTwelve, BuildError> {
        Ok(TradeWsUpdateMetaTwelve {
            trade_ws_meta_fields_fields: self
                .trade_ws_meta_fields_fields
                .ok_or_else(|| BuildError::missing_field("trade_ws_meta_fields_fields"))?,
            trade_update: self
                .trade_update
                .ok_or_else(|| BuildError::missing_field("trade_update"))?,
        })
    }
}
