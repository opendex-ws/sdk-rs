pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradeBaseSwapsItemZero {
    #[serde(flatten)]
    pub executed_trade_swap_row_fields: ExecutedTradeSwapRow,
    /// Buy strategy for this swap: `MARKET`, `DIP` with `dipPct`, or `LIMIT` with `priceUsd`.
    pub strategy: BuyStrategy,
    /// Identifies this executed swap as the token-purchase leg of the trade.
    pub side: TradeBaseSwapsItemZeroSide,
}

impl TradeBaseSwapsItemZero {
    pub fn builder() -> TradeBaseSwapsItemZeroBuilder {
        <TradeBaseSwapsItemZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeBaseSwapsItemZeroBuilder {
    executed_trade_swap_row_fields: Option<ExecutedTradeSwapRow>,
    strategy: Option<BuyStrategy>,
    side: Option<TradeBaseSwapsItemZeroSide>,
}

impl TradeBaseSwapsItemZeroBuilder {
    pub fn executed_trade_swap_row_fields(mut self, value: ExecutedTradeSwapRow) -> Self {
        self.executed_trade_swap_row_fields = Some(value);
        self
    }

    pub fn strategy(mut self, value: BuyStrategy) -> Self {
        self.strategy = Some(value);
        self
    }

    pub fn side(mut self, value: TradeBaseSwapsItemZeroSide) -> Self {
        self.side = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeBaseSwapsItemZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`executed_trade_swap_row_fields`](TradeBaseSwapsItemZeroBuilder::executed_trade_swap_row_fields)
    /// - [`strategy`](TradeBaseSwapsItemZeroBuilder::strategy)
    /// - [`side`](TradeBaseSwapsItemZeroBuilder::side)
    pub fn build(self) -> Result<TradeBaseSwapsItemZero, BuildError> {
        Ok(TradeBaseSwapsItemZero {
            executed_trade_swap_row_fields: self
                .executed_trade_swap_row_fields
                .ok_or_else(|| BuildError::missing_field("executed_trade_swap_row_fields"))?,
            strategy: self
                .strategy
                .ok_or_else(|| BuildError::missing_field("strategy"))?,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
        })
    }
}
