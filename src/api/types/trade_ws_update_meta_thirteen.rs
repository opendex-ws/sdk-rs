pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeWsUpdateMetaThirteen {
    #[serde(flatten)]
    pub trade_ws_meta_fields_fields: TradeWsMetaFields,
    /// The literal value `TRADE_ABORT_CONFIRMED`, confirming that a trade abort was processed. The accompanying detail uses action `ABORT`, and trade tracking continues; clients should continue tracking the trade unless another update indicates otherwise.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: TradeWsUpdateMetaThirteenTradeUpdate,
}

impl TradeWsUpdateMetaThirteen {
    pub fn builder() -> TradeWsUpdateMetaThirteenBuilder {
        <TradeWsUpdateMetaThirteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeWsUpdateMetaThirteenBuilder {
    trade_ws_meta_fields_fields: Option<TradeWsMetaFields>,
    trade_update: Option<TradeWsUpdateMetaThirteenTradeUpdate>,
}

impl TradeWsUpdateMetaThirteenBuilder {
    pub fn trade_ws_meta_fields_fields(mut self, value: TradeWsMetaFields) -> Self {
        self.trade_ws_meta_fields_fields = Some(value);
        self
    }

    pub fn trade_update(mut self, value: TradeWsUpdateMetaThirteenTradeUpdate) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeWsUpdateMetaThirteen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_ws_meta_fields_fields`](TradeWsUpdateMetaThirteenBuilder::trade_ws_meta_fields_fields)
    /// - [`trade_update`](TradeWsUpdateMetaThirteenBuilder::trade_update)
    pub fn build(self) -> Result<TradeWsUpdateMetaThirteen, BuildError> {
        Ok(TradeWsUpdateMetaThirteen {
            trade_ws_meta_fields_fields: self
                .trade_ws_meta_fields_fields
                .ok_or_else(|| BuildError::missing_field("trade_ws_meta_fields_fields"))?,
            trade_update: self
                .trade_update
                .ok_or_else(|| BuildError::missing_field("trade_update"))?,
        })
    }
}
