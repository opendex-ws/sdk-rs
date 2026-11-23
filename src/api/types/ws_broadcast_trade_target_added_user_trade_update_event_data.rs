pub use crate::prelude::*;

/// Payload emitted for the `TARGET_ADDED` lifecycle after a target is added and the trade is refreshed. It contains the refreshed visible trade and details of the added target, including the `AddTarget` request, applied settings, and resulting target.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetAddedUserTradeUpdateEventData {
    /// Details for a `TARGET_ADDED` user trade update, including the action, request, applied settings, and resulting target. The update is published with the refreshed visible trade and the user trades list update.
    pub detail: TargetAddedDetail,
    /// Current visible state of the user’s trade after a target is added. The trade may be active or completed; use its status and lifecycle-specific fields to interpret it.
    pub trade: TradeWsTrade,
}

impl WsBroadcastTradeTargetAddedUserTradeUpdateEventData {
    pub fn builder() -> WsBroadcastTradeTargetAddedUserTradeUpdateEventDataBuilder {
        <WsBroadcastTradeTargetAddedUserTradeUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetAddedUserTradeUpdateEventDataBuilder {
    detail: Option<TargetAddedDetail>,
    trade: Option<TradeWsTrade>,
}

impl WsBroadcastTradeTargetAddedUserTradeUpdateEventDataBuilder {
    pub fn detail(mut self, value: TargetAddedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trade(mut self, value: TradeWsTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetAddedUserTradeUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeTargetAddedUserTradeUpdateEventDataBuilder::detail)
    /// - [`trade`](WsBroadcastTradeTargetAddedUserTradeUpdateEventDataBuilder::trade)
    pub fn build(self) -> Result<WsBroadcastTradeTargetAddedUserTradeUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeTargetAddedUserTradeUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
