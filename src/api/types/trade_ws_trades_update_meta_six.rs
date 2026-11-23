pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TradeWsTradesUpdateMetaSix {
    #[serde(flatten)]
    pub trade_ws_meta_fields_fields: TradeWsMetaFields,
    /// Identifies the affected trade-list bucket: `ACTIVE` for active trades or `COMPLETED` for completed trades. Apply the update only to that bucket.
    #[serde(rename = "tradeScope")]
    pub trade_scope: TradeWsScope,
    /// Identifies an update reporting that the affected trade's price changed. Its value is always `PRICE_UPDATED`; no update is emitted when the price is unchanged.
    #[serde(rename = "tradeUpdate")]
    pub trade_update: TradeWsTradesUpdateMetaSixTradeUpdate,
}

impl TradeWsTradesUpdateMetaSix {
    pub fn builder() -> TradeWsTradesUpdateMetaSixBuilder {
        <TradeWsTradesUpdateMetaSixBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeWsTradesUpdateMetaSixBuilder {
    trade_ws_meta_fields_fields: Option<TradeWsMetaFields>,
    trade_scope: Option<TradeWsScope>,
    trade_update: Option<TradeWsTradesUpdateMetaSixTradeUpdate>,
}

impl TradeWsTradesUpdateMetaSixBuilder {
    pub fn trade_ws_meta_fields_fields(mut self, value: TradeWsMetaFields) -> Self {
        self.trade_ws_meta_fields_fields = Some(value);
        self
    }

    pub fn trade_scope(mut self, value: TradeWsScope) -> Self {
        self.trade_scope = Some(value);
        self
    }

    pub fn trade_update(mut self, value: TradeWsTradesUpdateMetaSixTradeUpdate) -> Self {
        self.trade_update = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeWsTradesUpdateMetaSix`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trade_ws_meta_fields_fields`](TradeWsTradesUpdateMetaSixBuilder::trade_ws_meta_fields_fields)
    /// - [`trade_scope`](TradeWsTradesUpdateMetaSixBuilder::trade_scope)
    /// - [`trade_update`](TradeWsTradesUpdateMetaSixBuilder::trade_update)
    pub fn build(self) -> Result<TradeWsTradesUpdateMetaSix, BuildError> {
        Ok(TradeWsTradesUpdateMetaSix {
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
