pub use crate::prelude::*;

/// Payload containing the target-met details and affected trades.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetMetUserTradesUpdateEventData {
    /// Target and swap details for the target-met update, including the met target and associated swap IDs.
    pub detail: TargetMetDetail,
    /// Refreshed trade records for the list scope identified by meta.tradeScope. Apply them by trade ID, and remove any IDs listed in meta.removedTradeIds. The payload contains active or completed records according to `tradeScope`; a frame may include active-list removals and completed-list additions when a trade changes scope.
    pub trades: Vec<TradeWsTrade>,
}

impl WsBroadcastTradeTargetMetUserTradesUpdateEventData {
    pub fn builder() -> WsBroadcastTradeTargetMetUserTradesUpdateEventDataBuilder {
        <WsBroadcastTradeTargetMetUserTradesUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetMetUserTradesUpdateEventDataBuilder {
    detail: Option<TargetMetDetail>,
    trades: Option<Vec<TradeWsTrade>>,
}

impl WsBroadcastTradeTargetMetUserTradesUpdateEventDataBuilder {
    pub fn detail(mut self, value: TargetMetDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<TradeWsTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetMetUserTradesUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeTargetMetUserTradesUpdateEventDataBuilder::detail)
    /// - [`trades`](WsBroadcastTradeTargetMetUserTradesUpdateEventDataBuilder::trades)
    pub fn build(self) -> Result<WsBroadcastTradeTargetMetUserTradesUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeTargetMetUserTradesUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
