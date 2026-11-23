pub use crate::prelude::*;

/// Payload containing the trade affected by the confirmed swap and the swap confirmation details.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSwapConfirmedUserTradeUpdateEventData {
    /// Confirmation details for the swap, including its identifier, `BUY` or `SELL` side, and optional transaction hash and target snapshot.
    pub detail: SwapConfirmedDetail,
    /// The active or completed trade affected by the confirmed swap.
    pub trade: TradeWsTrade,
}

impl WsBroadcastTradeSwapConfirmedUserTradeUpdateEventData {
    pub fn builder() -> WsBroadcastTradeSwapConfirmedUserTradeUpdateEventDataBuilder {
        <WsBroadcastTradeSwapConfirmedUserTradeUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSwapConfirmedUserTradeUpdateEventDataBuilder {
    detail: Option<SwapConfirmedDetail>,
    trade: Option<TradeWsTrade>,
}

impl WsBroadcastTradeSwapConfirmedUserTradeUpdateEventDataBuilder {
    pub fn detail(mut self, value: SwapConfirmedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trade(mut self, value: TradeWsTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSwapConfirmedUserTradeUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeSwapConfirmedUserTradeUpdateEventDataBuilder::detail)
    /// - [`trade`](WsBroadcastTradeSwapConfirmedUserTradeUpdateEventDataBuilder::trade)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSwapConfirmedUserTradeUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeSwapConfirmedUserTradeUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
