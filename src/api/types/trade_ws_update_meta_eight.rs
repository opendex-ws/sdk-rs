pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeWsUpdateMetaEight {
    #[serde(flatten)]
    pub trade_ws_meta_fields_fields: TradeWsMetaFields,
    /// The fixed value `SETTINGS_UPDATED` identifies an update reporting that trade settings were updated.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: TradeWsUpdateMetaEightTradeUpdate,
}

impl TradeWsUpdateMetaEight {
    pub fn builder() -> TradeWsUpdateMetaEightBuilder {
        <TradeWsUpdateMetaEightBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeWsUpdateMetaEightBuilder {
    trade_ws_meta_fields_fields: Option<TradeWsMetaFields>,
    trade_update: Option<TradeWsUpdateMetaEightTradeUpdate>,
}

impl TradeWsUpdateMetaEightBuilder {
    pub fn trade_ws_meta_fields_fields(mut self, value: TradeWsMetaFields) -> Self {
        self.trade_ws_meta_fields_fields = Some(value);
        self
    }

    pub fn trade_update(mut self, value: TradeWsUpdateMetaEightTradeUpdate) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeWsUpdateMetaEight`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_ws_meta_fields_fields`](TradeWsUpdateMetaEightBuilder::trade_ws_meta_fields_fields)
    /// - [`trade_update`](TradeWsUpdateMetaEightBuilder::trade_update)
    pub fn build(self) -> Result<TradeWsUpdateMetaEight, BuildError> {
        Ok(TradeWsUpdateMetaEight {
            trade_ws_meta_fields_fields: self
                .trade_ws_meta_fields_fields
                .ok_or_else(|| BuildError::missing_field("trade_ws_meta_fields_fields"))?,
            trade_update: self
                .trade_update
                .ok_or_else(|| BuildError::missing_field("trade_update"))?,
        })
    }
}
