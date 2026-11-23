pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsUserTradeUpdateEventMessageData {
    pub detail: SolSwapQuickConfirmDetail,
    pub trade: TradeWsTrade,
}

impl WsUserTradeUpdateEventMessageData {
    pub fn builder() -> WsUserTradeUpdateEventMessageDataBuilder {
        <WsUserTradeUpdateEventMessageDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserTradeUpdateEventMessageDataBuilder {
    detail: Option<SolSwapQuickConfirmDetail>,
    trade: Option<TradeWsTrade>,
}

impl WsUserTradeUpdateEventMessageDataBuilder {
    pub fn detail(mut self, value: SolSwapQuickConfirmDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trade(mut self, value: TradeWsTrade) -> Self {
        self.trade = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsUserTradeUpdateEventMessageData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsUserTradeUpdateEventMessageDataBuilder::detail)
    /// - [`trade`](WsUserTradeUpdateEventMessageDataBuilder::trade)
    pub fn build(self) -> Result<WsUserTradeUpdateEventMessageData, BuildError> {
        Ok(WsUserTradeUpdateEventMessageData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trade: self
                .trade
                .ok_or_else(|| BuildError::missing_field("trade"))?,
        })
    }
}
