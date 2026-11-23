pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeWsUpdateMetaTwo {
    #[serde(flatten)]
    pub trade_ws_meta_fields_fields: TradeWsMetaFields,
    /// The fixed value `BUY_SUBMITTED` identifies an update reporting that a buy swap was submitted.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: TradeWsUpdateMetaTwoTradeUpdate,
}

impl TradeWsUpdateMetaTwo {
    pub fn builder() -> TradeWsUpdateMetaTwoBuilder {
        <TradeWsUpdateMetaTwoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeWsUpdateMetaTwoBuilder {
    trade_ws_meta_fields_fields: Option<TradeWsMetaFields>,
    trade_update: Option<TradeWsUpdateMetaTwoTradeUpdate>,
}

impl TradeWsUpdateMetaTwoBuilder {
    pub fn trade_ws_meta_fields_fields(mut self, value: TradeWsMetaFields) -> Self {
        self.trade_ws_meta_fields_fields = Some(value);
        self
    }

    pub fn trade_update(mut self, value: TradeWsUpdateMetaTwoTradeUpdate) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeWsUpdateMetaTwo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_ws_meta_fields_fields`](TradeWsUpdateMetaTwoBuilder::trade_ws_meta_fields_fields)
    /// - [`trade_update`](TradeWsUpdateMetaTwoBuilder::trade_update)
    pub fn build(self) -> Result<TradeWsUpdateMetaTwo, BuildError> {
        Ok(TradeWsUpdateMetaTwo {
            trade_ws_meta_fields_fields: self
                .trade_ws_meta_fields_fields
                .ok_or_else(|| BuildError::missing_field("trade_ws_meta_fields_fields"))?,
            trade_update: self
                .trade_update
                .ok_or_else(|| BuildError::missing_field("trade_update"))?,
        })
    }
}
