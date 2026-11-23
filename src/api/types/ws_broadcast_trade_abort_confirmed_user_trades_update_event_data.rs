pub use crate::prelude::*;

/// Contains the trades affected by the confirmed abort or cancellation and details of that action.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeAbortConfirmedUserTradesUpdateEventData {
    /// Details the confirmed abort or cancellation, including its action type, affected swap IDs, and whether trade tracking stopped.
    pub detail: TradeAbortCancelDetail,
    /// Trades affected by the confirmed abort or cancellation, represented after the action. Each trade may be active or completed.
    pub trades: Vec<TradeWsTrade>,
}

impl WsBroadcastTradeAbortConfirmedUserTradesUpdateEventData {
    pub fn builder() -> WsBroadcastTradeAbortConfirmedUserTradesUpdateEventDataBuilder {
        <WsBroadcastTradeAbortConfirmedUserTradesUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeAbortConfirmedUserTradesUpdateEventDataBuilder {
    detail: Option<TradeAbortCancelDetail>,
    trades: Option<Vec<TradeWsTrade>>,
}

impl WsBroadcastTradeAbortConfirmedUserTradesUpdateEventDataBuilder {
    pub fn detail(mut self, value: TradeAbortCancelDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<TradeWsTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeAbortConfirmedUserTradesUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeAbortConfirmedUserTradesUpdateEventDataBuilder::detail)
    /// - [`trades`](WsBroadcastTradeAbortConfirmedUserTradesUpdateEventDataBuilder::trades)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeAbortConfirmedUserTradesUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeAbortConfirmedUserTradesUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
