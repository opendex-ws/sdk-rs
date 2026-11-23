pub use crate::prelude::*;

/// Payload for a `SETTINGS_UPDATED` user-trade frame, containing the affected active or completed trade and details of the settings update. The details include the `UPDATE_SETTINGS` action, the submitted settings request, and the settings reported as applied; the applied-settings diff may be empty.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventData {
    /// Details of the settings update, including the `UPDATE_SETTINGS` action, the submitted request, and the settings reported as applied.
    pub detail: SettingsUpdatedDetail,
    /// Trade snapshot associated with the settings update, representing the trade in its current active or completed state.
    pub trade: TradeWsTrade,
}

impl WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventData {
    pub fn builder() -> WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventDataBuilder {
        <WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventDataBuilder {
    detail: Option<SettingsUpdatedDetail>,
    trade: Option<TradeWsTrade>,
}

impl WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventDataBuilder {
    pub fn detail(mut self, value: SettingsUpdatedDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trade(mut self, value: TradeWsTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventDataBuilder::detail)
    /// - [`trade`](WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventDataBuilder::trade)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeSettingsUpdatedUserTradeUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
