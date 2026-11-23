pub use crate::prelude::*;

/// Payload for the `BUY_CREATED` update. `trades` contains the current records in the affected active or completed list scope, and `detail` identifies the buy operation that caused the update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeBuyCreatedUserTradesUpdateEventData {
    /// Details of the buy operation that caused the update. `action` is `BUY`, `swapIds` identifies its pending buy swap, and `request` contains the buy intent. The optional `appliedSettings` member reports server-applied settings when available and is omitted otherwise.
    pub detail: BuyCreatedDetail,
    /// Trade records refreshed by this event within the affected list scope. Records may represent active or completed trades.
    pub trades: Vec<TradeWsTrade>,
}

impl WsBroadcastTradeBuyCreatedUserTradesUpdateEventData {
    pub fn builder() -> WsBroadcastTradeBuyCreatedUserTradesUpdateEventDataBuilder {
        <WsBroadcastTradeBuyCreatedUserTradesUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeBuyCreatedUserTradesUpdateEventDataBuilder {
    detail: Option<BuyCreatedDetail>,
    trades: Option<Vec<TradeWsTrade>>,
}

impl WsBroadcastTradeBuyCreatedUserTradesUpdateEventDataBuilder {
    pub fn detail(mut self, value: BuyCreatedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<TradeWsTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeBuyCreatedUserTradesUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeBuyCreatedUserTradesUpdateEventDataBuilder::detail)
    /// - [`trades`](WsBroadcastTradeBuyCreatedUserTradesUpdateEventDataBuilder::trades)
    pub fn build(self) -> Result<WsBroadcastTradeBuyCreatedUserTradesUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeBuyCreatedUserTradesUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
