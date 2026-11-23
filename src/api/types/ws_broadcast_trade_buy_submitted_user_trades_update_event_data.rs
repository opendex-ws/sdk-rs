pub use crate::prelude::*;

/// Payload with refreshed trade rows and details of the submitted buy swap for one `ACTIVE` or `COMPLETED` trade-list scope.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeBuySubmittedUserTradesUpdateEventData {
    /// Details of the submitted buy swap, including its swap ID, `BUY` side, submission timestamp, and an optional transaction hash.
    pub detail: SwapSubmittedDetail,
    /// Refreshed visible trade rows for the single list bucket identified by `meta.tradeScope`. The array may be empty and does not represent the complete user trade list.
    pub trades: Vec<TradeWsTrade>,
}

impl WsBroadcastTradeBuySubmittedUserTradesUpdateEventData {
    pub fn builder() -> WsBroadcastTradeBuySubmittedUserTradesUpdateEventDataBuilder {
        <WsBroadcastTradeBuySubmittedUserTradesUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeBuySubmittedUserTradesUpdateEventDataBuilder {
    detail: Option<SwapSubmittedDetail>,
    trades: Option<Vec<TradeWsTrade>>,
}

impl WsBroadcastTradeBuySubmittedUserTradesUpdateEventDataBuilder {
    pub fn detail(mut self, value: SwapSubmittedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<TradeWsTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeBuySubmittedUserTradesUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeBuySubmittedUserTradesUpdateEventDataBuilder::detail)
    /// - [`trades`](WsBroadcastTradeBuySubmittedUserTradesUpdateEventDataBuilder::trades)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeBuySubmittedUserTradesUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeBuySubmittedUserTradesUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
