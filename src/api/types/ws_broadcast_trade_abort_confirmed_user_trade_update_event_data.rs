pub use crate::prelude::*;

/// Contains the affected trade and details of the confirmed abort or cancellation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeAbortConfirmedUserTradeUpdateEventData {
    /// Describes the confirmed abort or cancellation, including its action type, affected swap IDs, and whether trade tracking stopped.
    pub detail: TradeAbortCancelDetail,
    /// The affected trade after the confirmed abort or cancellation. The trade may still be active or may be completed.
    pub trade: TradeWsTrade,
}

impl WsBroadcastTradeAbortConfirmedUserTradeUpdateEventData {
    pub fn builder() -> WsBroadcastTradeAbortConfirmedUserTradeUpdateEventDataBuilder {
        <WsBroadcastTradeAbortConfirmedUserTradeUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeAbortConfirmedUserTradeUpdateEventDataBuilder {
    detail: Option<TradeAbortCancelDetail>,
    trade: Option<TradeWsTrade>,
}

impl WsBroadcastTradeAbortConfirmedUserTradeUpdateEventDataBuilder {
    pub fn detail(mut self, value: TradeAbortCancelDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trade(mut self, value: TradeWsTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeAbortConfirmedUserTradeUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeAbortConfirmedUserTradeUpdateEventDataBuilder::detail)
    /// - [`trade`](WsBroadcastTradeAbortConfirmedUserTradeUpdateEventDataBuilder::trade)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeAbortConfirmedUserTradeUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeAbortConfirmedUserTradeUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
