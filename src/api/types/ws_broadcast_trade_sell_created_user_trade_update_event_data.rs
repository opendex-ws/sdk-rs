pub use crate::prelude::*;

/// Payload containing the current trade state and the details of the sell operation that created or refreshed it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSellCreatedUserTradeUpdateEventData {
    /// Details of the sell operation, including the `SELL` action, the sell request, and the swap IDs associated with the operation.
    pub detail: SellCreatedDetail,
    /// Current state of the trade affected by this sell operation, represented as either an active or completed trade.
    pub trade: TradeWsTrade,
}

impl WsBroadcastTradeSellCreatedUserTradeUpdateEventData {
    pub fn builder() -> WsBroadcastTradeSellCreatedUserTradeUpdateEventDataBuilder {
        <WsBroadcastTradeSellCreatedUserTradeUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSellCreatedUserTradeUpdateEventDataBuilder {
    detail: Option<SellCreatedDetail>,
    trade: Option<TradeWsTrade>,
}

impl WsBroadcastTradeSellCreatedUserTradeUpdateEventDataBuilder {
    pub fn detail(mut self, value: SellCreatedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trade(mut self, value: TradeWsTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSellCreatedUserTradeUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeSellCreatedUserTradeUpdateEventDataBuilder::detail)
    /// - [`trade`](WsBroadcastTradeSellCreatedUserTradeUpdateEventDataBuilder::trade)
    pub fn build(self) -> Result<WsBroadcastTradeSellCreatedUserTradeUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeSellCreatedUserTradeUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
