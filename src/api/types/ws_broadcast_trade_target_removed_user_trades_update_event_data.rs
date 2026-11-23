pub use crate::prelude::*;

/// Payload containing the current trades for the scope in `meta.tradeScope` and details of the completed `REMOVE_TARGET` action.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetRemovedUserTradesUpdateEventData {
    /// Details of the completed `REMOVE_TARGET` action, including the request that was processed and the settings applied afterward.
    pub detail: TargetRemovedDetail,
    /// Current trades in the scope identified by `meta.tradeScope`; each item may be active or completed.
    pub trades: Vec<TradeWsTrade>,
}

impl WsBroadcastTradeTargetRemovedUserTradesUpdateEventData {
    pub fn builder() -> WsBroadcastTradeTargetRemovedUserTradesUpdateEventDataBuilder {
        <WsBroadcastTradeTargetRemovedUserTradesUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetRemovedUserTradesUpdateEventDataBuilder {
    detail: Option<TargetRemovedDetail>,
    trades: Option<Vec<TradeWsTrade>>,
}

impl WsBroadcastTradeTargetRemovedUserTradesUpdateEventDataBuilder {
    pub fn detail(mut self, value: TargetRemovedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<TradeWsTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetRemovedUserTradesUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeTargetRemovedUserTradesUpdateEventDataBuilder::detail)
    /// - [`trades`](WsBroadcastTradeTargetRemovedUserTradesUpdateEventDataBuilder::trades)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeTargetRemovedUserTradesUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeTargetRemovedUserTradesUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
