pub use crate::prelude::*;

/// Payload for a settings-update broadcast, containing refreshed trades for the active or completed scope identified by `meta.tradeScope` and details of the settings change. Use `meta.affectedTradeIds` and `meta.removedTradeIds` to reconcile the list.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventData {
    /// Details of the `UPDATE_SETTINGS` action, including the complete submitted settings request and an `appliedSettings` diff. In this WebSocket event, the diff is empty; use the refreshed trade data to determine the resulting settings.
    pub detail: SettingsUpdatedDetail,
    /// Current trades in the active or completed scope specified by `meta.tradeScope`.
    pub trades: Vec<TradeWsTrade>,
}

impl WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventData {
    pub fn builder() -> WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventDataBuilder {
        <WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventDataBuilder {
    detail: Option<SettingsUpdatedDetail>,
    trades: Option<Vec<TradeWsTrade>>,
}

impl WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventDataBuilder {
    pub fn detail(mut self, value: SettingsUpdatedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<TradeWsTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventDataBuilder::detail)
    /// - [`trades`](WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventDataBuilder::trades)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeSettingsUpdatedUserTradesUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
