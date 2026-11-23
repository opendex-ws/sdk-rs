pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WsUserTradesUpdateEventMessageData {
    pub detail: TradeAbortCancelDetail,
    pub trades: Vec<TradeWsTrade>,
}

impl WsUserTradesUpdateEventMessageData {
    pub fn builder() -> WsUserTradesUpdateEventMessageDataBuilder {
        <WsUserTradesUpdateEventMessageDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WsUserTradesUpdateEventMessageDataBuilder {
    detail: Option<TradeAbortCancelDetail>,
    trades: Option<Vec<TradeWsTrade>>,
}

impl WsUserTradesUpdateEventMessageDataBuilder {
    pub fn detail(mut self, value: TradeAbortCancelDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn trades(mut self, value: Vec<TradeWsTrade>) -> Self {
        self.trades = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WsUserTradesUpdateEventMessageData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](WsUserTradesUpdateEventMessageDataBuilder::detail)
    /// - [`trades`](WsUserTradesUpdateEventMessageDataBuilder::trades)
    pub fn build(self) -> Result<WsUserTradesUpdateEventMessageData, BuildError> {
        Ok(WsUserTradesUpdateEventMessageData {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            trades: self
                .trades
                .ok_or_else(|| BuildError::missing_field("trades"))?,
        })
    }
}
