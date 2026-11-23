pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeWsUpdateMetaEleven {
    #[serde(flatten)]
    pub trade_ws_meta_fields_fields: TradeWsMetaFields,
    /// The literal value `TARGET_REMOVED`, indicating that a trade target was removed. The accompanying update details include the removal action, request, and resulting settings.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: TradeWsUpdateMetaElevenTradeUpdate,
}

impl TradeWsUpdateMetaEleven {
    pub fn builder() -> TradeWsUpdateMetaElevenBuilder {
        <TradeWsUpdateMetaElevenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeWsUpdateMetaElevenBuilder {
    trade_ws_meta_fields_fields: Option<TradeWsMetaFields>,
    trade_update: Option<TradeWsUpdateMetaElevenTradeUpdate>,
}

impl TradeWsUpdateMetaElevenBuilder {
    pub fn trade_ws_meta_fields_fields(mut self, value: TradeWsMetaFields) -> Self {
        self.trade_ws_meta_fields_fields = Some(value);
        self
    }

    pub fn trade_update(mut self, value: TradeWsUpdateMetaElevenTradeUpdate) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeWsUpdateMetaEleven`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_ws_meta_fields_fields`](TradeWsUpdateMetaElevenBuilder::trade_ws_meta_fields_fields)
    /// - [`trade_update`](TradeWsUpdateMetaElevenBuilder::trade_update)
    pub fn build(self) -> Result<TradeWsUpdateMetaEleven, BuildError> {
        Ok(TradeWsUpdateMetaEleven {
            trade_ws_meta_fields_fields: self
                .trade_ws_meta_fields_fields
                .ok_or_else(|| BuildError::missing_field("trade_ws_meta_fields_fields"))?,
            trade_update: self
                .trade_update
                .ok_or_else(|| BuildError::missing_field("trade_update"))?,
        })
    }
}
