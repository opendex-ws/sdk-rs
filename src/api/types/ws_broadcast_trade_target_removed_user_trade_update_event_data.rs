pub use crate::prelude::*;

/// Payload for a `TARGET_REMOVED` user trade update, containing the refreshed trade and details of the removed target.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetRemovedUserTradeUpdateEventData {
    /// Details of the removed target, including the removal action, identifying request, and settings applied afterward.
    pub detail: TargetRemovedDetail,
    /// Trade affected by the target removal.
    pub trade: TradeWsTrade,
}

impl WsBroadcastTradeTargetRemovedUserTradeUpdateEventData {
    pub fn builder() -> WsBroadcastTradeTargetRemovedUserTradeUpdateEventDataBuilder {
        <WsBroadcastTradeTargetRemovedUserTradeUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetRemovedUserTradeUpdateEventDataBuilder {
    detail: Option<TargetRemovedDetail>,
    trade: Option<TradeWsTrade>,
}

impl WsBroadcastTradeTargetRemovedUserTradeUpdateEventDataBuilder {
    pub fn detail(mut self, value: TargetRemovedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trade(mut self, value: TradeWsTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetRemovedUserTradeUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeTargetRemovedUserTradeUpdateEventDataBuilder::detail)
    /// - [`trade`](WsBroadcastTradeTargetRemovedUserTradeUpdateEventDataBuilder::trade)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeTargetRemovedUserTradeUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeTargetRemovedUserTradeUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
