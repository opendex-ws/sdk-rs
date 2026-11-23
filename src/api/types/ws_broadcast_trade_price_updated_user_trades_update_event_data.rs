pub use crate::prelude::*;

/// Payload for a price update. `trades` contains refreshed trade records; reconcile them using their IDs and `meta.tradeScope`, and handle removals listed in `meta.removedTradeIds`. `detail` is empty for this event.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WsBroadcastTradePriceUpdatedUserTradesUpdateEventData {
    /// Empty object for a price-driven user-trades update; it contains no detail fields. Use `data.trades` for refreshed trade values and the event metadata’s affected or removed trade IDs to correlate changes.
    pub detail: PriceUpdatedDetail,
    /// Visible trades refreshed by this update for the active or completed list identified by `meta.tradeScope`. This array contains affected rows, not the complete user-trade list; reconcile removals using `meta.removedTradeIds`.
    pub trades: Vec<TradeWsTrade>,
}

impl WsBroadcastTradePriceUpdatedUserTradesUpdateEventData {
    pub fn builder() -> WsBroadcastTradePriceUpdatedUserTradesUpdateEventDataBuilder {
        <WsBroadcastTradePriceUpdatedUserTradesUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradePriceUpdatedUserTradesUpdateEventDataBuilder {
    detail: Option<PriceUpdatedDetail>,
    trades: Option<Vec<TradeWsTrade>>,
}

impl WsBroadcastTradePriceUpdatedUserTradesUpdateEventDataBuilder {
    pub fn detail(mut self, value: PriceUpdatedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<TradeWsTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradePriceUpdatedUserTradesUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradePriceUpdatedUserTradesUpdateEventDataBuilder::detail)
    /// - [`trades`](WsBroadcastTradePriceUpdatedUserTradesUpdateEventDataBuilder::trades)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradePriceUpdatedUserTradesUpdateEventData, BuildError> {
        Ok(WsBroadcastTradePriceUpdatedUserTradesUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
