pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActiveTradePendingSwapsItemZero {
    #[serde(flatten)]
    pub pending_trade_swap_row_fields: PendingTradeSwapRow,
    #[serde(flatten)]
    pub pending_buy_core_fields: PendingBuyCore,
    /// Identifies this pending swap as a buy. The value is always `BUY`.
    pub side: ActiveTradePendingSwapsItemZeroSide,
}

impl ActiveTradePendingSwapsItemZero {
    pub fn builder() -> ActiveTradePendingSwapsItemZeroBuilder {
        <ActiveTradePendingSwapsItemZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ActiveTradePendingSwapsItemZeroBuilder {
    pending_trade_swap_row_fields: Option<PendingTradeSwapRow>,
    pending_buy_core_fields: Option<PendingBuyCore>,
    side: Option<ActiveTradePendingSwapsItemZeroSide>,
}

impl ActiveTradePendingSwapsItemZeroBuilder {
    pub fn pending_trade_swap_row_fields(mut self, value: PendingTradeSwapRow) -> Self {
        self.pending_trade_swap_row_fields = Some(value);
        self
    }

    pub fn pending_buy_core_fields(mut self, value: PendingBuyCore) -> Self {
        self.pending_buy_core_fields = Some(value);
        self
    }

    pub fn side(mut self, value: ActiveTradePendingSwapsItemZeroSide) -> Self {
        self.side = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ActiveTradePendingSwapsItemZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pending_trade_swap_row_fields`](ActiveTradePendingSwapsItemZeroBuilder::pending_trade_swap_row_fields)
    /// - [`pending_buy_core_fields`](ActiveTradePendingSwapsItemZeroBuilder::pending_buy_core_fields)
    /// - [`side`](ActiveTradePendingSwapsItemZeroBuilder::side)
    pub fn build(self) -> Result<ActiveTradePendingSwapsItemZero, BuildError> {
        Ok(ActiveTradePendingSwapsItemZero {
            pending_trade_swap_row_fields: self
                .pending_trade_swap_row_fields
                .ok_or_else(|| BuildError::missing_field("pending_trade_swap_row_fields"))?,
            pending_buy_core_fields: self
                .pending_buy_core_fields
                .ok_or_else(|| BuildError::missing_field("pending_buy_core_fields"))?,
            side: self.side.ok_or_else(|| BuildError::missing_field("side"))?,
        })
    }
}
