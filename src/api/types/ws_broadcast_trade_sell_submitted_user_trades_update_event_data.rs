pub use crate::prelude::*;

/// Refreshed trade list and details for the submitted sell swap.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSellSubmittedUserTradesUpdateEventData {
    /// Identifies the submitted swap by trade ID, `BUY` or `SELL` side, submission time, and optional transaction hash.
    pub detail: SwapSubmittedDetail,
    /// Current trades in the active or completed scope identified by `meta.tradeScope`.
    pub trades: Vec<TradeWsTrade>,
}

impl WsBroadcastTradeSellSubmittedUserTradesUpdateEventData {
    pub fn builder() -> WsBroadcastTradeSellSubmittedUserTradesUpdateEventDataBuilder {
        <WsBroadcastTradeSellSubmittedUserTradesUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSellSubmittedUserTradesUpdateEventDataBuilder {
    detail: Option<SwapSubmittedDetail>,
    trades: Option<Vec<TradeWsTrade>>,
}

impl WsBroadcastTradeSellSubmittedUserTradesUpdateEventDataBuilder {
    pub fn detail(mut self, value: SwapSubmittedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<TradeWsTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSellSubmittedUserTradesUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeSellSubmittedUserTradesUpdateEventDataBuilder::detail)
    /// - [`trades`](WsBroadcastTradeSellSubmittedUserTradesUpdateEventDataBuilder::trades)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSellSubmittedUserTradesUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeSellSubmittedUserTradesUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
