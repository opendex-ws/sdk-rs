pub use crate::prelude::*;

/// Payload containing the refreshed active or completed trade and details identifying the swap finalization, including the finalized trade ID.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSwapFinalizedUserTradeUpdateEventData {
    /// Details of the swap that reached finalization, including the associated trade ID.
    pub detail: SwapFinalizedDetail,
    /// Latest representation of the affected trade after swap finalization. The trade may remain active or may be completed.
    pub trade: TradeWsTrade,
}

impl WsBroadcastTradeSwapFinalizedUserTradeUpdateEventData {
    pub fn builder() -> WsBroadcastTradeSwapFinalizedUserTradeUpdateEventDataBuilder {
        <WsBroadcastTradeSwapFinalizedUserTradeUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSwapFinalizedUserTradeUpdateEventDataBuilder {
    detail: Option<SwapFinalizedDetail>,
    trade: Option<TradeWsTrade>,
}

impl WsBroadcastTradeSwapFinalizedUserTradeUpdateEventDataBuilder {
    pub fn detail(mut self, value: SwapFinalizedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trade(mut self, value: TradeWsTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSwapFinalizedUserTradeUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeSwapFinalizedUserTradeUpdateEventDataBuilder::detail)
    /// - [`trade`](WsBroadcastTradeSwapFinalizedUserTradeUpdateEventDataBuilder::trade)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSwapFinalizedUserTradeUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeSwapFinalizedUserTradeUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
