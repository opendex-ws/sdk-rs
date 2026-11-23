pub use crate::prelude::*;

/// Payload for a `USER_TRADE_UPDATE` frame with `tradeUpdate` set to `SWAP_QUICK_CONFIRM`. Includes the affected active or completed trade and its Solana swap quick-confirmation details.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventData {
    /// Solana swap quick-confirmation details. For `BUY`, `spent` is in SOL and `received` is in token units; for `SELL`, `spent` is in token units and `received` is in SOL. The fee is in SOL, token amounts use the token mint's decimal scale, and `messageType` is `SWAP_QUICK_CONFIRM`.
    pub detail: SolSwapQuickConfirmDetail,
    /// The affected active or completed trade for this Solana swap quick-confirmation update.
    pub trade: TradeWsTrade,
}

impl WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventData {
    pub fn builder() -> WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventDataBuilder {
        <WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventDataBuilder {
    detail: Option<SolSwapQuickConfirmDetail>,
    trade: Option<TradeWsTrade>,
}

impl WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventDataBuilder {
    pub fn detail(mut self, value: SolSwapQuickConfirmDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trade(mut self, value: TradeWsTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventDataBuilder::detail)
    /// - [`trade`](WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventDataBuilder::trade)
    pub fn build(
        self,
    ) -> Result<WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventData, BuildError> {
        Ok(WsBroadcastTradeSwapQuickConfirmUserTradeUpdateEventData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
