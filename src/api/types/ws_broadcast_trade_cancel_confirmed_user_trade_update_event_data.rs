pub use crate::prelude::*;

/// Payload for a `TRADE_CANCEL_CONFIRMED` user trade update. It contains `detail` with the cancellation action, associated swap IDs, and whether tracking stopped; this event does not include a `trade` field.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WsBroadcastTradeCancelConfirmedUserTradeUpdateEventData {
    /// Details of the confirmed cancellation operation. `action` is `CANCEL` or `ABORT_ALL`; `swapIds` lists associated swap IDs and may be empty when no specific IDs are supplied; `trackingStopped` is always `true` for this event.
    pub detail: TradeAbortCancelDetail,
}

impl WsBroadcastTradeCancelConfirmedUserTradeUpdateEventData {
    pub fn builder() -> WsBroadcastTradeCancelConfirmedUserTradeUpdateEventDataBuilder {
        <WsBroadcastTradeCancelConfirmedUserTradeUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeCancelConfirmedUserTradeUpdateEventDataBuilder {
    detail: Option<TradeAbortCancelDetail>,
}

impl WsBroadcastTradeCancelConfirmedUserTradeUpdateEventDataBuilder {
    pub fn detail(mut self, value: TradeAbortCancelDetail) -> Self {
        self.detail = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeCancelConfirmedUserTradeUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeCancelConfirmedUserTradeUpdateEventDataBuilder::detail)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeCancelConfirmedUserTradeUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeCancelConfirmedUserTradeUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
        })
    }
}
