pub use crate::prelude::*;

/// Payload containing the complete refreshed trade-list snapshot for the scope identified by meta.tradeScope, along with cancellation details.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeCancelConfirmedUserTradesUpdateEventData {
    /// Cancellation outcome, including the action, associated swap IDs, and whether trade tracking stopped. For this event, the action is CANCEL or ABORT_ALL, and `trackingStopped` is `true`.
    pub detail: TradeAbortCancelDetail,
    /// Complete refreshed list of the user's active or completed trades, according to meta.tradeScope, after the cancellation is confirmed. Trades removed from the represented list are reported separately in meta.removedTradeIds.
    pub trades: Vec<TradeWsTrade>,
}

impl WsBroadcastTradeCancelConfirmedUserTradesUpdateEventData {
    pub fn builder() -> WsBroadcastTradeCancelConfirmedUserTradesUpdateEventDataBuilder {
        <WsBroadcastTradeCancelConfirmedUserTradesUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeCancelConfirmedUserTradesUpdateEventDataBuilder {
    detail: Option<TradeAbortCancelDetail>,
    trades: Option<Vec<TradeWsTrade>>,
}

impl WsBroadcastTradeCancelConfirmedUserTradesUpdateEventDataBuilder {
    pub fn detail(mut self, value: TradeAbortCancelDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<TradeWsTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeCancelConfirmedUserTradesUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeCancelConfirmedUserTradesUpdateEventDataBuilder::detail)
    /// - [`trades`](WsBroadcastTradeCancelConfirmedUserTradesUpdateEventDataBuilder::trades)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeCancelConfirmedUserTradesUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeCancelConfirmedUserTradesUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
