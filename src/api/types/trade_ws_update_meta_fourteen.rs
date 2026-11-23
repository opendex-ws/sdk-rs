pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeWsUpdateMetaFourteen {
    #[serde(flatten)]
    pub trade_ws_meta_fields_fields: TradeWsMetaFields,
    /// The literal value `TRADE_CANCEL_CONFIRMED`, confirming that trade cancellation or tracking termination was processed. The accompanying detail reports `trackingStopped: true`, provides the cancellation action (`CANCEL` or `ABORT_ALL`), and supplies the trade IDs to remove through `removedTradeIds`; no trade object is included.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: TradeWsUpdateMetaFourteenTradeUpdate,
}

impl TradeWsUpdateMetaFourteen {
    pub fn builder() -> TradeWsUpdateMetaFourteenBuilder {
        <TradeWsUpdateMetaFourteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeWsUpdateMetaFourteenBuilder {
    trade_ws_meta_fields_fields: Option<TradeWsMetaFields>,
    trade_update: Option<TradeWsUpdateMetaFourteenTradeUpdate>,
}

impl TradeWsUpdateMetaFourteenBuilder {
    pub fn trade_ws_meta_fields_fields(mut self, value: TradeWsMetaFields) -> Self {
        self.trade_ws_meta_fields_fields = Some(value);
        self
    }

    pub fn trade_update(mut self, value: TradeWsUpdateMetaFourteenTradeUpdate) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeWsUpdateMetaFourteen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_ws_meta_fields_fields`](TradeWsUpdateMetaFourteenBuilder::trade_ws_meta_fields_fields)
    /// - [`trade_update`](TradeWsUpdateMetaFourteenBuilder::trade_update)
    pub fn build(self) -> Result<TradeWsUpdateMetaFourteen, BuildError> {
        Ok(TradeWsUpdateMetaFourteen {
            trade_ws_meta_fields_fields: self
                .trade_ws_meta_fields_fields
                .ok_or_else(|| BuildError::missing_field("trade_ws_meta_fields_fields"))?,
            trade_update: self
                .trade_update
                .ok_or_else(|| BuildError::missing_field("trade_update"))?,
        })
    }
}
