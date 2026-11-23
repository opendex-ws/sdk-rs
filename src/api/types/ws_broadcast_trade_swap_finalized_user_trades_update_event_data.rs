pub use crate::prelude::*;

/// Payload containing the trade records refreshed by the finalized swap and details identifying that swap.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WsBroadcastTradeSwapFinalizedUserTradesUpdateEventData {
    /// Details of the swap that reached finalization, including the affected trade ID.
    pub detail: SwapFinalizedDetail,
    /// Trade records refreshed by this event; each record belongs to either the active or completed trade list.
    pub trades: Vec<TradeWsTrade>,
}

impl WsBroadcastTradeSwapFinalizedUserTradesUpdateEventData {
    pub fn builder() -> WsBroadcastTradeSwapFinalizedUserTradesUpdateEventDataBuilder {
        <WsBroadcastTradeSwapFinalizedUserTradesUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSwapFinalizedUserTradesUpdateEventDataBuilder {
    detail: Option<SwapFinalizedDetail>,
    trades: Option<Vec<TradeWsTrade>>,
}

impl WsBroadcastTradeSwapFinalizedUserTradesUpdateEventDataBuilder {
    pub fn detail(mut self, value: SwapFinalizedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<TradeWsTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSwapFinalizedUserTradesUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeSwapFinalizedUserTradesUpdateEventDataBuilder::detail)
    /// - [`trades`](WsBroadcastTradeSwapFinalizedUserTradesUpdateEventDataBuilder::trades)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSwapFinalizedUserTradesUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeSwapFinalizedUserTradesUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
