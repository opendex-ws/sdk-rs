pub use crate::prelude::*;

/// Payload for a `BUY_CREATED` user trade update, containing the affected active or completed trade and the details of the BUY operation that created it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeBuyCreatedUserTradeUpdateEventData {
    /// Details of the BUY operation that created the trade. Includes the `BUY` action, swap IDs, original buy request, and optionally the settings applied by the server; `appliedSettings` is omitted when none were applied.
    pub detail: BuyCreatedDetail,
    /// The visible trade snapshot affected by the `BUY_CREATED` event, after the operation. It represents either an active or completed trade.
    pub trade: TradeWsTrade,
}

impl WsBroadcastTradeBuyCreatedUserTradeUpdateEventData {
    pub fn builder() -> WsBroadcastTradeBuyCreatedUserTradeUpdateEventDataBuilder {
        <WsBroadcastTradeBuyCreatedUserTradeUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeBuyCreatedUserTradeUpdateEventDataBuilder {
    detail: Option<BuyCreatedDetail>,
    trade: Option<TradeWsTrade>,
}

impl WsBroadcastTradeBuyCreatedUserTradeUpdateEventDataBuilder {
    pub fn detail(mut self, value: BuyCreatedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trade(mut self, value: TradeWsTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeBuyCreatedUserTradeUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeBuyCreatedUserTradeUpdateEventDataBuilder::detail)
    /// - [`trade`](WsBroadcastTradeBuyCreatedUserTradeUpdateEventDataBuilder::trade)
    pub fn build(self) -> Result<WsBroadcastTradeBuyCreatedUserTradeUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeBuyCreatedUserTradeUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
