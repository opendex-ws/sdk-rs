pub use crate::prelude::*;

/// Payload containing the refreshed trade record and details of the target-met update.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetMetUserTradeUpdateEventData {
    /// Details of the target that was met and the swap IDs associated with the update.
    pub detail: TargetMetDetail,
    /// Refreshed trade record associated with the target-met update. The record may represent an active or completed trade.
    pub trade: TradeWsTrade,
}

impl WsBroadcastTradeTargetMetUserTradeUpdateEventData {
    pub fn builder() -> WsBroadcastTradeTargetMetUserTradeUpdateEventDataBuilder {
        <WsBroadcastTradeTargetMetUserTradeUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetMetUserTradeUpdateEventDataBuilder {
    detail: Option<TargetMetDetail>,
    trade: Option<TradeWsTrade>,
}

impl WsBroadcastTradeTargetMetUserTradeUpdateEventDataBuilder {
    pub fn detail(mut self, value: TargetMetDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trade(mut self, value: TradeWsTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetMetUserTradeUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeTargetMetUserTradeUpdateEventDataBuilder::detail)
    /// - [`trade`](WsBroadcastTradeTargetMetUserTradeUpdateEventDataBuilder::trade)
    pub fn build(self) -> Result<WsBroadcastTradeTargetMetUserTradeUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeTargetMetUserTradeUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
