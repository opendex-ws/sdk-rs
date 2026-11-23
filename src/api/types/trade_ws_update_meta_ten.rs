pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeWsUpdateMetaTen {
    #[serde(flatten)]
    pub trade_ws_meta_fields_fields: TradeWsMetaFields,
    /// The fixed value `TARGET_UPDATED` identifies an update reporting that a trade target was updated.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: TradeWsUpdateMetaTenTradeUpdate,
}

impl TradeWsUpdateMetaTen {
    pub fn builder() -> TradeWsUpdateMetaTenBuilder {
        <TradeWsUpdateMetaTenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeWsUpdateMetaTenBuilder {
    trade_ws_meta_fields_fields: Option<TradeWsMetaFields>,
    trade_update: Option<TradeWsUpdateMetaTenTradeUpdate>,
}

impl TradeWsUpdateMetaTenBuilder {
    pub fn trade_ws_meta_fields_fields(mut self, value: TradeWsMetaFields) -> Self {
        self.trade_ws_meta_fields_fields = Some(value);
        self
    }

    pub fn trade_update(mut self, value: TradeWsUpdateMetaTenTradeUpdate) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeWsUpdateMetaTen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_ws_meta_fields_fields`](TradeWsUpdateMetaTenBuilder::trade_ws_meta_fields_fields)
    /// - [`trade_update`](TradeWsUpdateMetaTenBuilder::trade_update)
    pub fn build(self) -> Result<TradeWsUpdateMetaTen, BuildError> {
        Ok(TradeWsUpdateMetaTen {
            trade_ws_meta_fields_fields: self
                .trade_ws_meta_fields_fields
                .ok_or_else(|| BuildError::missing_field("trade_ws_meta_fields_fields"))?,
            trade_update: self
                .trade_update
                .ok_or_else(|| BuildError::missing_field("trade_update"))?,
        })
    }
}
