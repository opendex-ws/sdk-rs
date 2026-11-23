pub use crate::prelude::*;

/// Updated trade-list payload for the sell-created operation. `trades` contains the current trades for the scope identified by `meta.tradeScope` and may be empty; `detail` identifies the sell operation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSellCreatedUserTradesUpdateEventData {
    /// Details of the sell operation that triggered this update. `action` is `SELL`; `request.pct` is the requested nonnegative sell percentage in percentage points (`50` means 50%); and `swapIds` contains the associated swap IDs.
    pub detail: SellCreatedDetail,
    /// Current trades in the list scope identified by `meta.tradeScope`. Each item is an active or completed trade.
    pub trades: Vec<TradeWsTrade>,
}

impl WsBroadcastTradeSellCreatedUserTradesUpdateEventData {
    pub fn builder() -> WsBroadcastTradeSellCreatedUserTradesUpdateEventDataBuilder {
        <WsBroadcastTradeSellCreatedUserTradesUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSellCreatedUserTradesUpdateEventDataBuilder {
    detail: Option<SellCreatedDetail>,
    trades: Option<Vec<TradeWsTrade>>,
}

impl WsBroadcastTradeSellCreatedUserTradesUpdateEventDataBuilder {
    pub fn detail(mut self, value: SellCreatedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<TradeWsTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSellCreatedUserTradesUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeSellCreatedUserTradesUpdateEventDataBuilder::detail)
    /// - [`trades`](WsBroadcastTradeSellCreatedUserTradesUpdateEventDataBuilder::trades)
    pub fn build(self) -> Result<WsBroadcastTradeSellCreatedUserTradesUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeSellCreatedUserTradesUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
