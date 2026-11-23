pub use crate::prelude::*;

/// Payload for a target-added trade update, including target-addition details and refreshed visible trades for one selected active or completed trade-list scope.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetAddedUserTradesUpdateEventData {
    /// Details of the added trade target, including the add-target action, submitted configuration, applied settings, and resulting target.
    pub detail: TargetAddedDetail,
    /// Visible trade rows refreshed by this target-added update for the list scope in `meta.tradeScope`. This array contains only the refreshed rows for one list bucket, not the complete user trade list; hidden or no-longer-tracked trades are omitted.
    pub trades: Vec<TradeWsTrade>,
}

impl WsBroadcastTradeTargetAddedUserTradesUpdateEventData {
    pub fn builder() -> WsBroadcastTradeTargetAddedUserTradesUpdateEventDataBuilder {
        <WsBroadcastTradeTargetAddedUserTradesUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetAddedUserTradesUpdateEventDataBuilder {
    detail: Option<TargetAddedDetail>,
    trades: Option<Vec<TradeWsTrade>>,
}

impl WsBroadcastTradeTargetAddedUserTradesUpdateEventDataBuilder {
    pub fn detail(mut self, value: TargetAddedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<TradeWsTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetAddedUserTradesUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeTargetAddedUserTradesUpdateEventDataBuilder::detail)
    /// - [`trades`](WsBroadcastTradeTargetAddedUserTradesUpdateEventDataBuilder::trades)
    pub fn build(self) -> Result<WsBroadcastTradeTargetAddedUserTradesUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeTargetAddedUserTradesUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
