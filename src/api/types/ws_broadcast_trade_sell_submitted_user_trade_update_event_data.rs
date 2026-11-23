pub use crate::prelude::*;

/// Payload containing the trade affected by the submitted swap and the swap submission details.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSellSubmittedUserTradeUpdateEventData {
    /// Identifies the submitted swap, including its ID, `BUY` or `SELL` side, submission time, and an optional transaction hash.
    pub detail: SwapSubmittedDetail,
    /// Trade snapshot included with this visible `SELL_SUBMITTED` update. It may represent an active or completed trade when the update is emitted.
    pub trade: TradeWsTrade,
}

impl WsBroadcastTradeSellSubmittedUserTradeUpdateEventData {
    pub fn builder() -> WsBroadcastTradeSellSubmittedUserTradeUpdateEventDataBuilder {
        <WsBroadcastTradeSellSubmittedUserTradeUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSellSubmittedUserTradeUpdateEventDataBuilder {
    detail: Option<SwapSubmittedDetail>,
    trade: Option<TradeWsTrade>,
}

impl WsBroadcastTradeSellSubmittedUserTradeUpdateEventDataBuilder {
    pub fn detail(mut self, value: SwapSubmittedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trade(mut self, value: TradeWsTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSellSubmittedUserTradeUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeSellSubmittedUserTradeUpdateEventDataBuilder::detail)
    /// - [`trade`](WsBroadcastTradeSellSubmittedUserTradeUpdateEventDataBuilder::trade)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSellSubmittedUserTradeUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeSellSubmittedUserTradeUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
