pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TradeBaseSwapsItemOne {
    #[serde(flatten)]
    pub executed_trade_swap_row_fields: ExecutedTradeSwapRow,
    /// Identifies this executed swap as the token-sale leg of the trade. This SELL variant does not include a buy strategy and is used for confirmed SELL swaps.
    pub side: TradeBaseSwapsItemOneSide,
}

impl TradeBaseSwapsItemOne {
    pub fn builder() -> TradeBaseSwapsItemOneBuilder {
        <TradeBaseSwapsItemOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeBaseSwapsItemOneBuilder {
    executed_trade_swap_row_fields: Option<ExecutedTradeSwapRow>,
    side: Option<TradeBaseSwapsItemOneSide>,
}

impl TradeBaseSwapsItemOneBuilder {
    pub fn executed_trade_swap_row_fields(mut self, value: ExecutedTradeSwapRow) -> Self {
        self.executed_trade_swap_row_fields = Some(value);
        self
    }

    pub fn side(mut self, value: TradeBaseSwapsItemOneSide) -> Self {
        self.side = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeBaseSwapsItemOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`executed_trade_swap_row_fields`](TradeBaseSwapsItemOneBuilder::executed_trade_swap_row_fields)
    /// - [`side`](TradeBaseSwapsItemOneBuilder::side)
    pub fn build(self) -> Result<TradeBaseSwapsItemOne, BuildError> {
        Ok(TradeBaseSwapsItemOne {
            executed_trade_swap_row_fields: self
                .executed_trade_swap_row_fields
                .ok_or_else(|| BuildError::missing_field("executed_trade_swap_row_fields"))?,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
        })
    }
}
