pub use crate::prelude::*;

/// Payload containing the refreshed active or completed trade and the completed target-update details.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetUpdatedUserTradeUpdateEventData {
    /// Details of the completed target update, including the processed action and request, the settings applied afterward, and the updated target.
    pub detail: TargetUpdatedDetail,
    /// Refreshed active or completed trade affected by the target update.
    pub trade: TradeWsTrade,
}

impl WsBroadcastTradeTargetUpdatedUserTradeUpdateEventData {
    pub fn builder() -> WsBroadcastTradeTargetUpdatedUserTradeUpdateEventDataBuilder {
        <WsBroadcastTradeTargetUpdatedUserTradeUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetUpdatedUserTradeUpdateEventDataBuilder {
    detail: Option<TargetUpdatedDetail>,
    trade: Option<TradeWsTrade>,
}

impl WsBroadcastTradeTargetUpdatedUserTradeUpdateEventDataBuilder {
    pub fn detail(mut self, value: TargetUpdatedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trade(mut self, value: TradeWsTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetUpdatedUserTradeUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeTargetUpdatedUserTradeUpdateEventDataBuilder::detail)
    /// - [`trade`](WsBroadcastTradeTargetUpdatedUserTradeUpdateEventDataBuilder::trade)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeTargetUpdatedUserTradeUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeTargetUpdatedUserTradeUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
