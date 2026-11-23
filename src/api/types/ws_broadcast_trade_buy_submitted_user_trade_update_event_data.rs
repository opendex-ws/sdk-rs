pub use crate::prelude::*;

/// Payload for a `BUY_SUBMITTED` user trade update, containing one trade snapshot and the submitted swap details.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeBuySubmittedUserTradeUpdateEventData {
    /// Details of the submitted swap, including its BUY or SELL direction, swap ID, submission time, and transaction hash when available.
    pub detail: SwapSubmittedDetail,
    /// Current visible snapshot of the affected trade after the buy swap was submitted.
    pub trade: TradeWsTrade,
}

impl WsBroadcastTradeBuySubmittedUserTradeUpdateEventData {
    pub fn builder() -> WsBroadcastTradeBuySubmittedUserTradeUpdateEventDataBuilder {
        <WsBroadcastTradeBuySubmittedUserTradeUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeBuySubmittedUserTradeUpdateEventDataBuilder {
    detail: Option<SwapSubmittedDetail>,
    trade: Option<TradeWsTrade>,
}

impl WsBroadcastTradeBuySubmittedUserTradeUpdateEventDataBuilder {
    pub fn detail(mut self, value: SwapSubmittedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trade(mut self, value: TradeWsTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeBuySubmittedUserTradeUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeBuySubmittedUserTradeUpdateEventDataBuilder::detail)
    /// - [`trade`](WsBroadcastTradeBuySubmittedUserTradeUpdateEventDataBuilder::trade)
    pub fn build(self) -> Result<WsBroadcastTradeBuySubmittedUserTradeUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeBuySubmittedUserTradeUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
