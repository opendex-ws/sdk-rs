pub use crate::prelude::*;

/// Payload containing the refreshed trade list and details of the confirmed swap. The list scope is specified by `meta.tradeScope`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSwapConfirmedUserTradesUpdateEventData {
    /// Details of the confirmed swap, including its trade ID, `BUY` or `SELL` side, and any available transaction hash or target snapshot.
    pub detail: SwapConfirmedDetail,
    /// Current visible trades in the `ACTIVE` or `COMPLETED` list identified by `meta.tradeScope`. When a trade moves from active to completed, separate updates are produced for the affected scopes.
    pub trades: Vec<TradeWsTrade>,
}

impl WsBroadcastTradeSwapConfirmedUserTradesUpdateEventData {
    pub fn builder() -> WsBroadcastTradeSwapConfirmedUserTradesUpdateEventDataBuilder {
        <WsBroadcastTradeSwapConfirmedUserTradesUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSwapConfirmedUserTradesUpdateEventDataBuilder {
    detail: Option<SwapConfirmedDetail>,
    trades: Option<Vec<TradeWsTrade>>,
}

impl WsBroadcastTradeSwapConfirmedUserTradesUpdateEventDataBuilder {
    pub fn detail(mut self, value: SwapConfirmedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<TradeWsTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSwapConfirmedUserTradesUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeSwapConfirmedUserTradesUpdateEventDataBuilder::detail)
    /// - [`trades`](WsBroadcastTradeSwapConfirmedUserTradesUpdateEventDataBuilder::trades)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSwapConfirmedUserTradesUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeSwapConfirmedUserTradesUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
