pub use crate::prelude::*;

/// Contains the visible trade rows affected by the target update and details of the requested and applied target change. The rows cover only the affected active or completed scope identified by `meta.tradeScope`, not the complete list; reconcile them using the affected and removed trade IDs in `meta`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeTargetUpdatedUserTradesUpdateEventData {
    /// Details the target update, including the action, request, applied settings, and resulting target.
    pub detail: TargetUpdatedDetail,
    /// Visible trade rows affected by the target update within the trade-list scope identified by `meta.tradeScope`. This refresh includes affected rows only, not a complete global trade list; active and completed rows are published separately when applicable, and hidden or no-longer-tracked trades are excluded.
    pub trades: Vec<TradeWsTrade>,
}

impl WsBroadcastTradeTargetUpdatedUserTradesUpdateEventData {
    pub fn builder() -> WsBroadcastTradeTargetUpdatedUserTradesUpdateEventDataBuilder {
        <WsBroadcastTradeTargetUpdatedUserTradesUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeTargetUpdatedUserTradesUpdateEventDataBuilder {
    detail: Option<TargetUpdatedDetail>,
    trades: Option<Vec<TradeWsTrade>>,
}

impl WsBroadcastTradeTargetUpdatedUserTradesUpdateEventDataBuilder {
    pub fn detail(mut self, value: TargetUpdatedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<TradeWsTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeTargetUpdatedUserTradesUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeTargetUpdatedUserTradesUpdateEventDataBuilder::detail)
    /// - [`trades`](WsBroadcastTradeTargetUpdatedUserTradesUpdateEventDataBuilder::trades)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeTargetUpdatedUserTradesUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeTargetUpdatedUserTradesUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
